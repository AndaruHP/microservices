const { createProxyMiddleware } = require("http-proxy-middleware");
const { ROUTES } = require("./config");

function setupRoutes(app) {
  Object.entries(ROUTES).forEach(([path, config]) => {
    console.log(`Registering route: ${path} -> ${config.target}`);

    const proxy = createProxyMiddleware(path, {
      target: config.target,
      changeOrigin: true,
      pathRewrite: config.pathRewrite || undefined,
      onError: (err, req, res) => {
        console.error(`Proxy error for ${path}: ${err.message}`);
        res.status(502).json({
          error: "Bad Gateway",
          route: path,
          message: err.message,
        });
      },
      onProxyRes: (proxyRes, req) => {
        console.log(`[${req.method}] ${req.path} -> ${proxyRes.statusCode}`);
      },
    });

    app.use(path, proxy);
  });

  console.log(`Routes registered: ${Object.keys(ROUTES).join(", ")}`);
}

module.exports = { setupRoutes };
