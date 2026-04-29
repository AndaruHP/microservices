const { EventStore } = require('./eventStore');
const { ProductAggregate } = require('./aggregate');

class QueryHandler {
  static async getProduct(id) {
    try {
      const aggregate = new ProductAggregate(id);
      await aggregate.load();
      if (aggregate.version === 0) {
        return null;
      }
      console.log(`[QueryHandler] Retrieved product: ${id}`);
      return aggregate.toProduct();
    } catch (error) {
      console.error(`[QueryHandler] Error retrieving product: ${error.message}`);
      throw error;
    }
  }

  static async getAllProducts() {
    try {
      const allEvents = await EventStore.getAllEvents();
      const productIds = [...new Set(allEvents.map(e => e.id))];
      const products = [];

      for (const id of productIds) {
        const aggregate = new ProductAggregate(id);
        await aggregate.load();
        if (aggregate.version > 0 && aggregate.name !== null) {
          products.push(aggregate.toProduct());
        }
      }

      console.log(`[QueryHandler] Retrieved ${products.length} products`);
      return products;
    } catch (error) {
      console.error(`[QueryHandler] Error retrieving products: ${error.message}`);
      throw error;
    }
  }

  static async getProductHistory(id) {
    try {
      const events = await EventStore.getEventsByAggregateId(id);
      console.log(`[QueryHandler] Retrieved history for product: ${id} (${events.length} events)`);
      return events;
    } catch (error) {
      console.error(`[QueryHandler] Error retrieving history: ${error.message}`);
      throw error;
    }
  }
}

module.exports = { QueryHandler };
