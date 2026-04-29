const express = require("express");
const { startGRPCServer } = require("./grpcServer");
const { startRESTGateway } = require("./restGateway");

async function start() {
  try {
    await startGRPCServer();
    console.log("[gRPC] Server started on port 9090");

    const restApp = startRESTGateway();
    const PORT = process.env.PORT || 8083;
    restApp.listen(PORT, () => {
      console.log(`[Server] REST gateway listening on port ${PORT}`);
    });
  } catch (err) {
    console.error("[Startup] Failed:", err.message);
    process.exit(1);
  }
}

start();
