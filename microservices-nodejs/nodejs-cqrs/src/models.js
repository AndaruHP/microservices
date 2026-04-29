class Product {
  constructor(id, name, price, quantity) {
    this.id = id;
    this.name = name;
    this.price = price;
    this.quantity = quantity;
  }
}

class ProductCreated {
  constructor(id, name, price, quantity) {
    this.type = 'ProductCreated';
    this.id = id;
    this.name = name;
    this.price = price;
    this.quantity = quantity;
    this.timestamp = new Date().toISOString();
  }
}

class ProductUpdated {
  constructor(id, name, price, quantity) {
    this.type = 'ProductUpdated';
    this.id = id;
    this.name = name;
    this.price = price;
    this.quantity = quantity;
    this.timestamp = new Date().toISOString();
  }
}

class ProductDeleted {
  constructor(id) {
    this.type = 'ProductDeleted';
    this.id = id;
    this.timestamp = new Date().toISOString();
  }
}

module.exports = { Product, ProductCreated, ProductUpdated, ProductDeleted };
