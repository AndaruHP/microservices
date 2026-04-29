const http = require("http");

describe("nodejs-websocket API", () => {
  let server;

  beforeAll(() => {
    const mod = require("../src/index");
    server = mod.server;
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
        port: 8082,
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

  test("POST /rooms creates a room", async () => {
    const res = await makeRequest("POST", "/rooms", { name: "test-room" });
    expect(res.status).toBe(201);
    expect(res.body.room).toHaveProperty("name", "test-room");
  });

  test("POST /rooms returns 400 with missing name", async () => {
    const res = await makeRequest("POST", "/rooms", {});
    expect(res.status).toBe(400);
  });

  test("GET /rooms lists rooms", async () => {
    await makeRequest("POST", "/rooms", { name: "list-test" });
    const res = await makeRequest("GET", "/rooms");
    expect(res.status).toBe(200);
    expect(res.body).toHaveProperty("rooms");
    expect(Array.isArray(res.body.rooms)).toBe(true);
  });

  test("DELETE /rooms/:name deletes a room", async () => {
    await makeRequest("POST", "/rooms", { name: "delete-me" });
    const res = await makeRequest("DELETE", "/rooms/delete-me");
    expect(res.status).toBe(200);
    expect(res.body.name).toBe("delete-me");
  });

  test("GET /health returns ok", async () => {
    const res = await makeRequest("GET", "/health");
    expect(res.status).toBe(200);
    expect(res.body.status).toBe("ok");
  });
});
