const { ProductAggregate } = require('./aggregate');

class CommandHandler {
  static async createProduct(id, name, price, quantity) {
    try {
      const product = await ProductAggregate.create(id, name, price, quantity);
      console.log(`[CommandHandler] Created product: ${id}`);
      return product.toProduct();
    } catch (error) {
      console.error(`[CommandHandler] Error creating product: ${error.message}`);
      throw error;
    }
  }

  static async updateProduct(id, name, price, quantity) {
    try {
      const product = await ProductAggregate.update(id, name, price, quantity);
      console.log(`[CommandHandler] Updated product: ${id}`);
      return product.toProduct();
    } catch (error) {
      console.error(`[CommandHandler] Error updating product: ${error.message}`);
      throw error;
    }
  }

  static async deleteProduct(id) {
    try {
      await ProductAggregate.delete(id);
      console.log(`[CommandHandler] Deleted product: ${id}`);
      return { id, deleted: true };
    } catch (error) {
      console.error(`[CommandHandler] Error deleting product: ${error.message}`);
      throw error;
    }
  }
}

module.exports = { CommandHandler };
