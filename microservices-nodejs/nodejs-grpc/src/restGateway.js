const express = require("express");
const grpc = require("@grpc/grpc-js");
const protoLoader = require("@grpc/proto-loader");

const PROTO_PATH = __dirname + "/../proto/order.proto";

function loadProto() {
  const packageDef = protoLoader.loadSync(PROTO_PATH, {
    keepCase: true,
    longs: String,
    enums: String,
    defaults: true,
    oneofs: true,
  });
  return grpc.loadPackageDefinition(packageDef).order;
}

function createGRPCClient() {
  const OrderService = loadProto().OrderService;
  return new OrderService(
    "localhost:9090",
    grpc.credentials.createInsecure()
  );
}

function startRESTGateway() {
  const app = express();
  app.use(express.json());

  const client = createGRPCClient();

  app.post("/api/orders", (req, res) => {
    const { customer, item, quantity } = req.body;
    if (!customer || !item) {
      return res.status(400).json({ error: '"customer" and "item" required' });
    }

    client.createOrder(
      { customer, item, quantity: quantity || 1 },
      (err, response) => {
        if (err) {
          return res.status(500).json({ error: err.message });
        }
        console.log(`[REST] Order created via gRPC: ${response.id}`);
        res.status(201).json(response);
      }
    );
  });

  app.get("/api/orders/:customer", (req, res) => {
    const call = client.getOrdersByCustomer({
      customer: req.params.customer,
    });

    const orders = [];
    call.on("data", (order) => {
      orders.push(order);
    });

    call.on("end", () => {
      console.log(`[REST] Retrieved ${orders.length} orders for ${req.params.customer}`);
      res.json({ orders });
    });

    call.on("error", (err) => {
      res.status(500).json({ error: err.message });
    });
  });

  app.get("/health", (req, res) => {
    res.json({ status: "ok", services: ["http:8083", "grpc:9090"] });
  });

  return app;
}

module.exports = { startRESTGateway };
