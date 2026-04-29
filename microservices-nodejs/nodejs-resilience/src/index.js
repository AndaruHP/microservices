const express = require('express');
const { triggerCircuitBreaker, getStats, circuitBreaker } = require('./circuitBreaker');
const { executeBulkhead, bulkhead } = require('./bulkhead');
const { executeRateLimited, rateLimiter } = require('./rateLimiter');
const { retry } = require('./retry');
const { withTimeout } = require('./timeLimiter');
const externalService = require('./externalService');

const app = express();
app.use(express.json());

const PORT = 8089;

app.post('/resilience/circuit-breaker', async (req, res) => {
  try {
    const result = await triggerCircuitBreaker();
    const stats = getStats();
    res.json({ result, stats });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/resilience/bulkhead', async (req, res) => {
  try {
    const { delay = 1000 } = req.body;
    const result = await executeBulkhead(async () => {
      await new Promise(resolve => setTimeout(resolve, delay));
      return { processed: true, delay };
    });
    const stats = bulkhead.getStats();
    res.json({ result, stats });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/resilience/rate-limiter', async (req, res) => {
  try {
    const result = await executeRateLimited(async () => {
      return { processed: true, timestamp: new Date().toISOString() };
    });
    const stats = rateLimiter.getStats();
    res.json({ result, stats });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(429).json({ error: error.message });
  }
});

app.post('/resilience/time-limiter', async (req, res) => {
  try {
    const { delay = 1000, timeout = 5000 } = req.body;
    const result = await withTimeout(async () => {
      await new Promise(resolve => setTimeout(resolve, delay));
      return { processed: true, delay };
    }, timeout);
    res.json(result);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(504).json({ error: error.message });
  }
});

app.post('/resilience/external-service/fail', async (req, res) => {
  try {
    externalService.setFailMode(true);
    res.json({ failMode: true, message: 'External service set to fail mode' });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/resilience/external-service/recover', async (req, res) => {
  try {
    externalService.setFailMode(false);
    circuitBreaker.close();
    res.json({ failMode: false, message: 'External service recovered' });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/resilience/external-service/count', async (req, res) => {
  try {
    const count = externalService.getCallCount();
    res.json({ callCount: count });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/resilience/retry', async (req, res) => {
  try {
    const { maxRetries = 3, delayMs = 1000 } = req.body;
    let attempts = 0;
    const result = await retry(async () => {
      attempts++;
      if (attempts < maxRetries) {
        throw new Error(`Simulated failure attempt ${attempts}`);
      }
      return { success: true, attempts };
    }, maxRetries, delayMs);
    res.json(result);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.listen(PORT, () => {
  console.log(`Resilience server running on port ${PORT}`);
});

module.exports = app;
