const express = require('express');
const productHandler = require('./productHandler');

const app = express();
const PORT = 8093;

app.use(express.json());

app.use('/products', productHandler);

const server = app.listen(PORT, () => {
  console.log(`Testcontainers service running on port ${PORT}`);
});

module.exports = server;
