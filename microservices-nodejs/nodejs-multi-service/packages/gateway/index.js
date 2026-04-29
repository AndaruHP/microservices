const express = require('express');
const { createProxyMiddleware } = require('http-proxy-middleware');
const { formatResponse, SERVICE_NAMES } = require('@microservices/shared');

const app = express();
const PORT = 8096;

app.use(express.json());

app.use('/api/orders', createProxyMiddleware({
  target: 'http://localhost:8094',
  changeOrigin: true
}));

app.use('/api/inventory', createProxyMiddleware({
  target: 'http://localhost:8095',
  changeOrigin: true
}));

app.get('/health', (req, res) => {
  res.json(formatResponse({
    services: {
      order: 'http://localhost:8094',
      inventory: 'http://localhost:8095'
    },
    uptime: process.uptime()
  }, 'Gateway is healthy'));
});

app.listen(PORT, () => {
  console.log(`Gateway running on port ${PORT}`);
  console.log(`Routes: /api/orders -> order-service:8094`);
  console.log(`Routes: /api/inventory -> inventory-service:8095`);
});
