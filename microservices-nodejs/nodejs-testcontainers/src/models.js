function createProduct(productData) {
  return {
    id: Date.now().toString(),
    name: productData.name,
    price: productData.price,
    category: productData.category || 'general',
    createdAt: new Date().toISOString()
  };
}

module.exports = { createProduct };
