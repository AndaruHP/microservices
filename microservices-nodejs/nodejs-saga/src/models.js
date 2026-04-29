module.exports = {
  ORDER_STATUSES: ["PENDING", "IN_PROGRESS", "COMPLETED", "FAILED"],
  SAGA_STEPS: ["validate_order", "reserve_inventory", "process_payment"],
};
