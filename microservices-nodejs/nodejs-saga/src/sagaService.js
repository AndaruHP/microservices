const { publishEvent } = require("./outboxService");
const { updateOrder, getOrder } = require("./repository");

const SAGA_STEPS = [
  { name: "validate_order", action: validateOrder, compensate: compensateValidate },
  { name: "reserve_inventory", action: reserveInventory, compensate: compensateReserve },
  { name: "process_payment", action: processPayment, compensate: compensatePayment },
];

async function executeSaga(orderId, order) {
  const completedSteps = [];

  try {
    for (const step of SAGA_STEPS) {
      console.log(`[Saga ${orderId}] Executing: ${step.name}`);
      await updateOrder(orderId, { status: "IN_PROGRESS", step: step.name });

      const result = await step.action(order);

      completedSteps.push({ name: step.name, status: "COMPLETED", result });
      console.log(`[Saga ${orderId}] Completed: ${step.name}`);

      await publishEvent({
        orderId,
        step: step.name,
        status: "COMPLETED",
        timestamp: new Date().toISOString(),
      });
    }

    await updateOrder(orderId, { status: "COMPLETED", steps: completedSteps });
    console.log(`[Saga ${orderId}] Saga completed successfully`);
  } catch (err) {
    console.error(`[Saga ${orderId}] Step failed: ${err.message}`);

    for (let i = completedSteps.length - 1; i >= 0; i--) {
      const completedStep = completedSteps[i];
      const sagaStep = SAGA_STEPS.find((s) => s.name === completedStep.name);
      if (sagaStep && sagaStep.compensate) {
        try {
          console.log(`[Saga ${orderId}] Compensating: ${sagaStep.name}`);
          await sagaStep.compensate(order);
          console.log(`[Saga ${orderId}] Compensated: ${sagaStep.name}`);
        } catch (compErr) {
          console.error(`[Saga ${orderId}] Compensation failed for ${sagaStep.name}: ${compErr.message}`);
        }
      }
    }

    await updateOrder(orderId, { status: "FAILED", steps: completedSteps });
    throw err;
  }
}

async function validateOrder(order) {
  if (!order.itemId) throw new Error("Invalid item ID");
  if (order.quantity <= 0) throw new Error("Invalid quantity");
  return { validated: true, timestamp: Date.now() };
}

function compensateValidate(_order) {
  console.log("  -> Compensate validate: no action needed");
  return Promise.resolve();
}

async function reserveInventory(order) {
  console.log(`  -> Reserving ${order.quantity} units of ${order.itemId}`);
  return { reserved: true, itemId: order.itemId, quantity: order.quantity };
}

function compensateReserve(order) {
  console.log(`  -> Releasing reservation for ${order.quantity} units of ${order.itemId}`);
  return Promise.resolve();
}

async function processPayment(_order) {
  console.log("  -> Processing payment");
  return { paymentId: `pay_${Date.now()}`, status: "processed" };
}

function compensatePayment(_order) {
  console.log("  -> Refunding payment");
  return Promise.resolve();
}

module.exports = { executeSaga };
