const express = require('express');
const orderHandler = require('./orderHandler');
const { metricsMiddleware, metricsEndpoint } = require('./metrics');
const { healthHandler } = require('./health');

const app = express();
const PORT = 8091;

app.use(express.json());
app.use(metricsMiddleware);

app.use('/orders', orderHandler);
app.get('/health', healthHandler);
app.get('/metrics', metricsEndpoint);

const server = app.listen(PORT, () => {
  console.log(`Observability service running on port ${PORT}`);
  console.log(`Metrics available at http://localhost:${PORT}/metrics`);
  console.log(`Health check at http://localhost:${PORT}/health`);
});

module.exports = server;
