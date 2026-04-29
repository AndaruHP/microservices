const redis = require('./redisConfig');

const CHANNEL = 'notifications';

let subscriber = null;

class PubSub {
  static async publish(message) {
    const payload = JSON.stringify({
      message,
      timestamp: new Date().toISOString()
    });
    const receivers = await redis.publish(CHANNEL, payload);
    console.log(`[PubSub] Published to ${CHANNEL}: ${receivers} subscriber(s) received`);
    return receivers;
  }

  static subscribe(callback) {
    if (!subscriber) {
      subscriber = redis.duplicate();
      subscriber.subscribe(CHANNEL);
      console.log(`[PubSub] Subscribed to ${CHANNEL}`);
    }
    subscriber.on('message', (channel, message) => {
      if (channel === CHANNEL) {
        const data = JSON.parse(message);
        console.log(`[PubSub] Received: ${data.message}`);
        callback(data);
      }
    });
  }

  static async disconnect() {
    if (subscriber) {
      await subscriber.unsubscribe(CHANNEL);
      await subscriber.quit();
      subscriber = null;
      console.log('[PubSub] Disconnected');
    }
  }
}

module.exports = { PubSub };
