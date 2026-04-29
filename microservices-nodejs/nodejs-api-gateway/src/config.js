const ROUTES = {
  "/api/orders": {
    target: "http://localhost:8081",
    description: "Order Service",
  },
  "/api/users": {
    target: "http://localhost:8082",
    description: "User Service",
  },
  "/api/products": {
    target: "http://localhost:8083",
    description: "Product Service",
  },
};

module.exports = { ROUTES };
