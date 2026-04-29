class QueryHandler
  def initialize(aggregate_root, event_store)
    @aggregate_root = aggregate_root
    @event_store = event_store
  end

  def get_product(id)
    product = @aggregate_root.get_product(id)
    return nil unless product
    product.to_h
  end

  def list_products
    @aggregate_root.all_products
  end

  def get_product_history(id)
    @event_store.get_events(id.to_s).map(&:to_h)
  end

  def all_events
    @event_store.all_events.map(&:to_h)
  end
end
