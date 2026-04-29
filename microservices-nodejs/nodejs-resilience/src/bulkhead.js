class Bulkhead {
  constructor(maxConcurrent) {
    this.maxConcurrent = maxConcurrent;
    this.current = 0;
    this.queue = [];
  }

  async execute(fn) {
    if (this.current < this.maxConcurrent) {
      this.current++;
      try {
        return await fn();
      } finally {
        this.current--;
        this._processQueue();
      }
    }

    return new Promise((resolve, reject) => {
      this.queue.push({ fn, resolve, reject });
      console.log(`[Bulkhead] Queued request (queue: ${this.queue.length})`);
    });
  }

  _processQueue() {
    if (this.queue.length > 0 && this.current < this.maxConcurrent) {
      const { fn, resolve, reject } = this.queue.shift();
      this.current++;
      fn().then(resolve).catch(reject).finally(() => {
        this.current--;
        this._processQueue();
      });
    }
  }

  getStats() {
    return {
      maxConcurrent: this.maxConcurrent,
      current: this.current,
      queued: this.queue.length
    };
  }
}

const bulkhead = new Bulkhead(3);

async function executeBulkhead(fn) {
  try {
    const result = await bulkhead.execute(fn);
    console.log(`[Bulkhead] Execution completed`);
    return result;
  } catch (error) {
    console.error(`[Bulkhead] Error: ${error.message}`);
    throw error;
  }
}

module.exports = { executeBulkhead, bulkhead };
