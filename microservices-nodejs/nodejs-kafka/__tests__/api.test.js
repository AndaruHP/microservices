const http = require("http");

describe("nodejs-kafka API", () => {
  let server;

  beforeAll(() => {
    server = require("../src/index");
  });

  afterAll(async () => {
    if (server && server.close) {
      await new Promise((resolve) => server.close(resolve));
    }
  });

  function makeRequest(method, path, body) {
    return new Promise((resolve, reject) => {
      const options = {
        hostname: "localhost",
        port: 8080,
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

  test("POST /orders returns 201 with valid payload", async () => {
    const res = await makeRequest("POST", "/orders", {
      item: "laptop",
      quantity: 1,
    });
    expect(res.status).toBe(201);
    expect(res.body.order).toHaveProperty("id");
    expect(res.body.order.item).toBe("laptop");
  });

  test("POST /orders returns 400 with missing item", async () => {
    const res = await makeRequest("POST", "/orders", {});
    expect(res.status).toBe(400);
  });

  test("GET /health returns status", async () => {
    const res = await makeRequest("GET", "/health");
    expect(res.status).toBe(200);
    expect(res.body).toHaveProperty("status");
  });
});
