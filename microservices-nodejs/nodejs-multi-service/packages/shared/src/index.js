function formatResponse(data, message = 'success') {
  return {
    success: true,
    message,
    data,
    timestamp: new Date().toISOString()
  };
}

function formatError(message = 'Internal server error', statusCode = 500) {
  return {
    success: false,
    message,
    statusCode,
    timestamp: new Date().toISOString()
  };
}

function generateId() {
  return Date.now().toString(36) + Math.random().toString(36).substr(2, 9);
}

const SERVICE_NAMES = {
  ORDER: 'order-service',
  INVENTORY: 'inventory-service',
  GATEWAY: 'gateway'
};

module.exports = { formatResponse, formatError, generateId, SERVICE_NAMES };
