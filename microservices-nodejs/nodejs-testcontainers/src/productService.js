const models = require('./models');
const repository = require('./repository');

async function createProduct(productData) {
  const product = models.createProduct(productData);
  const saved = await repository.save(product);
  console.log(`Product created: ${saved.id}`);
  return saved;
}

async function getProduct(productId) {
  return await repository.findById(productId);
}

async function updateProduct(productId, productData) {
  const existing = await repository.findById(productId);
  if (!existing) {
    return null;
  }
  const updated = { ...existing, ...productData, id: productId };
  return await repository.save(updated);
}

async function deleteProduct(productId) {
  const existing = await repository.findById(productId);
  if (!existing) {
    return false;
  }
  await repository.delete(productId);
  console.log(`Product deleted: ${productId}`);
  return true;
}

module.exports = { createProduct, getProduct, updateProduct, deleteProduct };
