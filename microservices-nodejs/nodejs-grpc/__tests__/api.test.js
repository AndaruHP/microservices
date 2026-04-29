const http = require("http");

describe("nodejs-grpc API", () => {
  let server;

  beforeAll(() => {
    server = require("../src/index");
  }, 15000);

  afterAll(async () => {
    if (server && server.close) {
      await new Promise((resolve) => server.close(resolve));
    }
  });

  function makeRequest(method, path, body) {
    return new Promise((resolve, reject) => {
      const options = {
        hostname: "localhost",
        port: 8083,
        path,
        method,
        headers: { "Content-Type": "application/json" },
      };
      const req = http.request(options, (res) => {
        let data = "";
        res.on("data", (chunk) => (data += chunk));
        res.on("end", () =>
          resolve({ status: res.statusCode, body: JSON.parse(data) })
        );
      });
      req.on("error", reject);
      if (body) req.write(JSON.stringify(body));
      req.end();
    });
  }

  test("POST /api/orders creates an order", async () => {
    const res = await makeRequest("POST", "/api/orders", {
      customer: "alice",
      item: "laptop",
      quantity: 1,
    });
    expect(res.status).toBe(201);
    expect(res.body).toHaveProperty("id");
    expect(res.body.customer).toBe("alice");
  }, 10000);

  test("POST /api/orders returns 400 with missing fields", async () => {
    const res = await makeRequest("POST", "/api/orders", {});
    expect(res.status).toBe(400);
  });

  test("GET /api/orders/:customer returns orders", async () => {
    await makeRequest("POST", "/api/orders", {
      customer: "stream-test",
      item: "mouse",
    });
    const res = await makeRequest("GET", "/api/orders/stream-test");
    expect(res.status).toBe(200);
    expect(res.body).toHaveProperty("orders");
    expect(Array.isArray(res.body.orders)).toBe(true);
  }, 10000);

  test("GET /health returns ok", async () => {
    const res = await makeRequest("GET", "/health");
    expect(res.status).toBe(200);
    expect(res.body.status).toBe("ok");
  });
});
