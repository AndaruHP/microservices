const events = [];

class EventStore {
  static async append(event) {
    events.push(event);
    console.log(`[EventStore] Event stored: ${event.type} for product ${event.id}`);
    return event;
  }

  static async getEventsByAggregateId(aggregateId) {
    return events.filter(e => e.id === aggregateId);
  }

  static async getAllEvents() {
    return [...events];
  }
}

module.exports = { EventStore };
