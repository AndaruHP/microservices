const express = require("express");
const { createOrder, getOrderStatus } = require("./orderService");
const { startEventListener } = require("./eventListener");

const app = express();
app.use(express.json());

app.post("/orders", async (req, res) => {
  try {
    const order = await createOrder(req.body);
    res.status(201).json(order);
  } catch (err) {
    console.error("Error creating order:", err.message);
    res.status(500).json({ error: "Failed to create order", message: err.message });
  }
});

app.get("/orders/:orderId", async (req, res) => {
  try {
    const order = await getOrderStatus(req.params.orderId);
    if (!order) {
      return res.status(404).json({ error: "Order not found" });
    }
    res.json(order);
  } catch (err) {
    console.error("Error getting order:", err.message);
    res.status(500).json({ error: "Failed to get order", message: err.message });
  }
});

const PORT = 8086;
app.listen(PORT, () => {
  console.log(`Saga orchestration service running on http://localhost:${PORT}`);
});
