const { executeSaga } = require("./sagaService");
const { saveOrder, getOrder } = require("./repository");

async function createOrder({ itemId, quantity, customerEmail }) {
  const orderId = `ord_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`;

  const order = {
    orderId,
    itemId: itemId || "item_001",
    quantity: quantity || 1,
    customerEmail: customerEmail || "customer@example.com",
    status: "PENDING",
    steps: [],
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  };

  await saveOrder(order);
  console.log(`Order created: ${orderId}`);

  executeSaga(orderId, order).catch((err) => {
    console.error(`Saga execution failed for ${orderId}:`, err.message);
  });

  return order;
}

async function getOrderStatus(orderId) {
  const order = await getOrder(orderId);
  return order;
}

module.exports = { createOrder, getOrderStatus };
