package main

import (
	"encoding/json"
	"log/slog"
	"net/http"
	"os"

	"github.com/gin-gonic/gin"
	"github.com/graphql-go/graphql"
)

func main() {
	logger := slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: slog.LevelInfo,
	}))
	slog.SetDefault(logger)

	store := NewStore()
	schema, err := BuildSchema(store)
	if err != nil {
		slog.Error("failed to build schema", "error", err)
		os.Exit(1)
	}

	router := gin.New()
	router.Use(gin.Recovery())
	router.Use(requestLogger())

	router.POST("/graphql", func(c *gin.Context) {
		var req struct {
			Query     string                 `json:"query"`
			Variables map[string]interface{} `json:"variables"`
		}
		if err := c.ShouldBindJSON(&req); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}

		params := graphql.Params{
			Schema:         schema,
			RequestString:  req.Query,
			VariableValues: req.Variables,
		}
		result := graphql.Do(params)

		if len(result.Errors) > 0 {
			slog.Warn("graphql errors", "count", len(result.Errors))
			c.JSON(http.StatusBadRequest, gin.H{"errors": result.Errors})
			return
		}

		data, _ := json.Marshal(result.Data)
		c.JSON(http.StatusOK, gin.H{"data": json.RawMessage(data)})
	})

	slog.Info("GraphQL server starting", "port", 8084)
	if err := router.Run(":8084"); err != nil {
		slog.Error("server failed", "error", err)
		os.Exit(1)
	}
}

func requestLogger() gin.HandlerFunc {
	return func(c *gin.Context) {
		c.Next()
		slog.Info("request",
			"method", c.Request.Method,
			"path", c.Request.URL.Path,
			"status", c.Writer.Status(),
		)
	}
}
