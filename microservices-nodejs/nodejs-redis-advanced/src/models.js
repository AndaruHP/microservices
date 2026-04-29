class DataRecord {
  constructor(key, value, ttl) {
    this.key = key;
    this.value = value;
    this.ttl = ttl || 60;
    this.createdAt = new Date().toISOString();
  }
}

class LockRequest {
  constructor(lockKey, clientId, ttl) {
    this.lockKey = lockKey;
    this.clientId = clientId;
    this.ttl = ttl || 10000;
  }
}

class RateLimitRequest {
  constructor(clientId, maxRequests, windowMs) {
    this.clientId = clientId;
    this.maxRequests = maxRequests || 10;
    this.windowMs = windowMs || 60000;
  }
}

module.exports = { DataRecord, LockRequest, RateLimitRequest };
