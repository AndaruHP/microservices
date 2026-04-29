function validateOrder(data) {
  if (!data || typeof data.customer !== "string" || !data.customer.trim()) {
    return { error: new Error('"customer" is required') };
  }
  if (typeof data.item !== "string" || !data.item.trim()) {
    return { error: new Error('"item" is required') };
  }
  return { value: data };
}

module.exports = { validateOrder };
