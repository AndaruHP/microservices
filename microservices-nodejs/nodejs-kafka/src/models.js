function validateOrder(data) {
  if (!data || typeof data.item !== "string" || !data.item.trim()) {
    return {
      error: new Error('"item" is required and must be a string'),
    };
  }
  return { value: data };
}

module.exports = { validateOrder };
