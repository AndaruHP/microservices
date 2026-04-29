const { ProductCreated, ProductUpdated, ProductDeleted } = require('./models');
const { EventStore } = require('./eventStore');

class ProductAggregate {
  constructor(id) {
    this.id = id;
    this.name = null;
    this.price = 0;
    this.quantity = 0;
    this.version = 0;
  }

  async load() {
    const events = await EventStore.getEventsByAggregateId(this.id);
    for (const event of events) {
      this.apply(event);
    }
  }

  apply(event) {
    switch (event.type) {
      case 'ProductCreated':
        this.name = event.name;
        this.price = event.price;
        this.quantity = event.quantity;
        break;
      case 'ProductUpdated':
        this.name = event.name;
        this.price = event.price;
        this.quantity = event.quantity;
        break;
      case 'ProductDeleted':
        this.name = null;
        this.price = 0;
        this.quantity = 0;
        break;
    }
    this.version++;
  }

  static async create(id, name, price, quantity) {
    const aggregate = new ProductAggregate(id);
    const event = new ProductCreated(id, name, price, quantity);
    await EventStore.append(event);
    aggregate.apply(event);
    console.log(`[Aggregate] Product created: ${id}`);
    return aggregate;
  }

  static async update(id, name, price, quantity) {
    const aggregate = new ProductAggregate(id);
    await aggregate.load();
    const event = new ProductUpdated(id, name, price, quantity);
    await EventStore.append(event);
    aggregate.apply(event);
    console.log(`[Aggregate] Product updated: ${id}`);
    return aggregate;
  }

  static async delete(id) {
    const aggregate = new ProductAggregate(id);
    await aggregate.load();
    const event = new ProductDeleted(id);
    await EventStore.append(event);
    aggregate.apply(event);
    console.log(`[Aggregate] Product deleted: ${id}`);
    return aggregate;
  }

  toProduct() {
    return {
      id: this.id,
      name: this.name,
      price: this.price,
      quantity: this.quantity,
      version: this.version
    };
  }
}

module.exports = { ProductAggregate };
