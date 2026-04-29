package main

import (
	"github.com/gin-gonic/gin"
	"github.com/prometheus/client_golang/prometheus"
	"github.com/prometheus/client_golang/prometheus/promauto"
	"github.com/prometheus/client_golang/prometheus/promhttp"
	"net/http"
	"time"
)

var (
	ordersCreatedTotal = promauto.NewCounter(prometheus.CounterOpts{
		Name: "orders_created_total",
		Help: "Total number of orders created",
	})

	ordersGauge = promauto.NewGauge(prometheus.GaugeOpts{
		Name: "orders_current_total",
		Help: "Current number of orders",
	})

	orderDurationHistogram = promauto.NewHistogram(prometheus.HistogramOpts{
		Name:    "order_creation_duration_seconds",
		Help:    "Time taken to create an order",
		Buckets: prometheus.DefBuckets,
	})

	httpRequestsTotal = promauto.NewCounterVec(
		prometheus.CounterOpts{
			Name: "http_requests_total",
			Help: "Total number of HTTP requests",
		},
		[]string{"method", "endpoint", "status"},
	)

	httpRequestDuration = promauto.NewHistogramVec(
		prometheus.HistogramOpts{
			Name:    "http_request_duration_seconds",
			Help:    "Duration of HTTP requests",
			Buckets: prometheus.DefBuckets,
		},
		[]string{"method", "endpoint"},
	)
)

func prometheusMiddleware() gin.HandlerFunc {
	return func(c *gin.Context) {
		start := time.Now()

		c.Next()

		status := http.StatusText(c.Writer.Status())
		if c.Writer.Status() == 0 {
			status = "OK"
		}

		httpRequestsTotal.WithLabelValues(c.Request.Method, c.FullPath(), status).Inc()
		httpRequestDuration.WithLabelValues(c.Request.Method, c.FullPath()).Observe(time.Since(start).Seconds())
	}
}

func setupMetrics() {
	ordersCreatedTotal.Add(0)
	ordersGauge.Set(0)
}

func incrementOrdersCreated() {
	ordersCreatedTotal.Inc()
}

func setOrdersGauge(count float64) {
	ordersGauge.Set(count)
}

func observeOrderDuration(duration time.Duration) {
	orderDurationHistogram.Observe(duration.Seconds())
}

func getPrometheusHandler() http.Handler {
	return promhttp.Handler()
}
