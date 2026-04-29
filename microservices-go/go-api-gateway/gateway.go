package main

import (
	"log/slog"
	"net/http"
	"net/http/httputil"
	"net/url"
	"strings"

	"github.com/gin-gonic/gin"
)

type Gateway struct {
	config GatewayConfig
}

func NewGateway(cfg GatewayConfig) *Gateway {
	return &Gateway{config: cfg}
}

func (g *Gateway) Proxy(c *gin.Context) {
	path := c.Request.URL.Path

	var targetURL string
	for _, route := range g.config.Routes {
		if strings.HasPrefix(path, route.PathPrefix) {
			targetURL = route.TargetURL
			break
		}
	}

	if targetURL == "" {
		c.JSON(http.StatusNotFound, gin.H{"error": "no route found"})
		return
	}

	target, err := url.Parse(targetURL)
	if err != nil {
		slog.Error("invalid target URL", "url", targetURL, "error", err)
		c.JSON(http.StatusBadGateway, gin.H{"error": "invalid upstream"})
		return
	}

	proxy := httputil.NewSingleHostReverseProxy(target)

	proxy.Director = func(req *http.Request) {
		req.URL.Scheme = target.Scheme
		req.URL.Host = target.Host
		req.Host = target.Host
		req.URL.Path = strings.TrimPrefix(req.URL.Path, routePrefix(path, g.config.Routes))
	}

	proxy.ErrorHandler = func(w http.ResponseWriter, r *http.Request, err error) {
		slog.Error("proxy error", "target", targetURL, "error", err)
		w.WriteHeader(http.StatusBadGateway)
		w.Write([]byte(`{"error":"upstream service unavailable"}`))
	}

	slog.Info("proxying request", "path", path, "target", targetURL)
	proxy.ServeHTTP(c.Writer, c.Request)
}

func routePrefix(path string, routes []Route) string {
	for _, route := range routes {
		if strings.HasPrefix(path, route.PathPrefix) {
			return route.PathPrefix
		}
	}
	return ""
}
