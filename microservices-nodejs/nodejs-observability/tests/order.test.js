const request = require("supertest");
const app = require("../src/index");

describe("Observability Service", () => {
  describe("POST /orders", () => {
    it("should create an order", async () => {
      const res = await request(app)
        .post("/orders")
        .send({ product: "Laptop", quantity: 2, price: 999.99 });
      expect(res.status).toBe(201);
      expect(res.body.product).toBe("Laptop");
      expect(res.body.id).toBeDefined();
    });

    it("should return 400 without product", async () => {
      const res = await request(app)
        .post("/orders")
        .send({ quantity: 1 });
      expect(res.status).toBe(400);
    });
  });

  describe("GET /orders/:id", () => {
    it("should get order by id", async () => {
      const create = await request(app)
        .post("/orders")
        .send({ product: "Phone", quantity: 1, price: 699 });
      const res = await request(app).get(`/orders/${create.body.id}`);
      expect(res.status).toBe(200);
      expect(res.body.product).toBe("Phone");
    });

    it("should return 404 for missing order", async () => {
      const res = await request(app).get("/orders/99999");
      expect(res.status).toBe(404);
    });
  });

  describe("GET /orders/count", () => {
    it("should return order count", async () => {
      const res = await request(app).get("/orders/count");
      expect(res.status).toBe(200);
      expect(res.body).toHaveProperty("count");
    });
  });

  describe("Health endpoints", () => {
    it("GET /health should return UP", async () => {
      const res = await request(app).get("/health");
      expect(res.status).toBe(200);
      expect(res.body.status).toBe("UP");
    });

    it("GET /metrics should return prometheus format", async () => {
      const res = await request(app).get("/metrics");
      expect(res.status).toBe(200);
      expect(res.text).toContain("http_requests_total");
    });
  });
});
