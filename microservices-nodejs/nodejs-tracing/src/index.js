const express = require('express');
const orderHandler = require('./orderHandler');
const { shutdownTracing } = require('./tracing');

const app = express();
const PORT = 8092;

app.use(express.json());

app.use('/orders', orderHandler);

const server = app.listen(PORT, () => {
  console.log(`Tracing service running on port ${PORT}`);
  console.log(`Jaeger UI available at http://localhost:16686`);
});

process.on('SIGTERM', async () => {
  console.log('SIGTERM received, shutting down...');
  await shutdownTracing();
  server.close(() => {
    console.log('Server closed');
    process.exit(0);
  });
});

module.exports = server;
