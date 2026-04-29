const grpc = require("@grpc/grpc-js");
const protoLoader = require("@grpc/proto-loader");
const { grpcInterceptor } = require("./grpcInterceptor");

const PROTO_PATH = __dirname + "/../proto/order.proto";

let orderStore = [];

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

async function startGRPCServer() {
  const server = new grpc.Server();
  server.use(grpcInterceptor);

  const OrderService = loadProto().OrderService;

  server.addService(OrderService.service, {
    createOrder: async (call, callback) => {
      try {
        const order = {
          id: Date.now().toString(),
          customer: call.request.customer,
          item: call.request.item,
          quantity: call.request.quantity,
          timestamp: new Date().toISOString(),
        };
        orderStore.push(order);
        console.log(`[gRPC] Created order ${order.id} for ${order.customer}`);
        callback(null, order);
      } catch (err) {
        callback({ code: grpc.status.INTERNAL, message: err.message });
      }
    },

    getOrdersByCustomer: async (call) => {
      const customer = call.request.customer;
      const orders = orderStore.filter((o) => o.customer === customer);
      console.log(`[gRPC] Streaming ${orders.length} orders for ${customer}`);

      for (const order of orders) {
        call.write(order);
      }
      call.end();
    },

    bulkCreateOrders: async (call, callback) => {
      const orders = [];
      call.on("data", (request) => {
        const order = {
          id: Date.now().toString() + Math.random().toString(36).slice(2, 6),
          customer: request.customer,
          item: request.item,
          quantity: request.quantity,
          timestamp: new Date().toISOString(),
        };
        orderStore.push(order);
        orders.push(order);
        console.log(`[gRPC] Bulk order ${order.id} for ${order.customer}`);
      });

      call.on("end", () => {
        console.log(`[gRPC] Bulk create complete: ${orders.length} orders`);
        callback(null, { total: orders.length, orders });
      });

      call.on("error", (err) => {
        callback({ code: grpc.status.INTERNAL, message: err.message });
      });
    },

    interactiveOrders: async (call) => {
      console.log("[gRPC] Interactive stream started");

      call.on("data", (request) => {
        const order = {
          id: Date.now().toString(),
          customer: request.customer,
          item: request.item,
          quantity: request.quantity,
          timestamp: new Date().toISOString(),
        };
        orderStore.push(order);
        console.log(`[gRPC] Interactive order ${order.id}`);
        call.write(order);
      });

      call.on("end", () => {
        console.log("[gRPC] Interactive stream ended");
        call.end();
      });

      call.on("error", (err) => {
        console.error("[gRPC] Interactive error:", err.message);
      });
    },
  });

  return new Promise((resolve) => {
    server.bindAsync(
      "0.0.0.0:9090",
      grpc.ServerCredentials.createInsecure(),
      () => {
        resolve(server);
      }
    );
  });
}

module.exports = { startGRPCServer, orderStore };
