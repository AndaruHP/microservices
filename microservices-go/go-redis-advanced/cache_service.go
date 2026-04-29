package main

import (
	"encoding/json"
	"fmt"
	"time"

	"github.com/gin-gonic/gin"
)

type CacheService struct {
	cache *RedisCache
}

func NewCacheService() *CacheService {
	return &CacheService{cache: NewRedisCache()}
}

func (cs *CacheService) GetData(c *gin.Context) {
	key := c.Param("key")

	if val, found := cs.cache.Get(c.Request.Context(), key); found {
		c.JSON(200, gin.H{"key": key, "value": val, "source": "cache"})
		return
	}

	c.JSON(404, gin.H{"error": "key not found", "key": key})
}

func (cs *CacheService) SetData(c *gin.Context) {
	key := c.Param("key")
	var req RedisData
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	ttl := 5 * time.Minute
	if req.TTL > 0 {
		ttl = req.TTL
	}

	valBytes, _ := json.Marshal(req.Value)
	if err := cs.cache.Set(c.Request.Context(), key, string(valBytes), ttl); err != nil {
		c.JSON(500, gin.H{"error": err.Error()})
		return
	}

	c.JSON(200, gin.H{"key": key, "value": req.Value, "ttl": ttl.Seconds()})
}

func (cs *CacheService) DeleteData(c *gin.Context) {
	key := c.Param("key")
	if err := cs.cache.Delete(c.Request.Context(), key); err != nil {
		c.JSON(500, gin.H{"error": err.Error()})
		return
	}

	c.JSON(200, gin.H{"message": "deleted", "key": key})
}

func (cs *CacheService) GetStats(c *gin.Context) {
	c.JSON(200, cs.cache.Stats())
}

func (cs *CacheService) GetWithCache(c *gin.Context) {
	key := c.Param("key")

	if val, found := cs.cache.Get(c.Request.Context(), "cached:"+key); found {
		c.JSON(200, gin.H{"key": key, "value": val, "source": "cache"})
		return
	}

	originValue := fmt.Sprintf("fetched-from-origin-%s", key)
	cs.cache.Set(c.Request.Context(), "cached:"+key, originValue, 1*time.Minute)

	c.JSON(200, gin.H{"key": key, "value": originValue, "source": "origin"})
}
