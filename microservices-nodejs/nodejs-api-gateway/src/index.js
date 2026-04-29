const express = require("express");
const { setupRoutes } = require("./gateway");
const { rateLimiter } = require("./middleware");

const app = express();
app.use(express.json());

app.use("/api", rateLimiter);

setupRoutes(app);

app.get("/health", (_req, res) => {
  res.json({ status: "ok", timestamp: new Date().toISOString() });
});

app.use((err, _req, res, _next) => {
  console.error("Gateway error:", err.message);
  res.status(500).json({ error: "Internal gateway error" });
});

const PORT = 8080;
app.listen(PORT, () => {
  console.log(`API Gateway running on http://localhost:${PORT}`);
});
