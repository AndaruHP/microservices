const express = require("express");
const { ApolloServer } = require("apollo-server-express");
const { typeDefs } = require("./schema");
const { resolvers } = require("./resolvers");
const { initModels } = require("./models");

async function startServer() {
  initModels();

  const app = express();

  const server = new ApolloServer({
    typeDefs,
    resolvers,
    context: () => ({}),
  });

  await server.start();
  server.applyMiddleware({ app, path: "/graphql" });

  const PORT = 8084;
  app.listen(PORT, () => {
    console.log(`GraphQL server running at http://localhost:${PORT}${server.graphqlPath}`);
  });
}

startServer().catch((err) => {
  console.error("Failed to start server:", err);
  process.exit(1);
});
