class AggregateRoot
  def initialize(event_store)
    @event_store = event_store
    @aggregates = {}
    @mutex = Mutex.new
  end

  def create_product(id, name, price)
    existing = @mutex.synchronize { @aggregates[id] }
    raise "Product #{id} already exists" if existing

    version = 1
    event = Event.new(
      aggregate_id: id.to_s,
      event_type: "ProductCreated",
      data: { name: name, price: price },
      version: version
    )
    @event_store.append(event)

    product = Product.new(id: id, name: name, price: price)
    @mutex.synchronize { @aggregates[id] = product }
    product
  end

  def update_product_name(id, name)
    product = find_aggregate(id)
    raise "Product #{id} not found" unless product

    version = product.version + 1
    event = Event.new(
      aggregate_id: id.to_s,
      event_type: "ProductNameUpdated",
      data: { name: name },
      version: version
    )
    @event_store.append(event)
    product.update_name(name)
    product
  end

  def update_product_price(id, price)
    product = find_aggregate(id)
    raise "Product #{id} not found" unless product

    version = product.version + 1
    event = Event.new(
      aggregate_id: id.to_s,
      event_type: "ProductPriceUpdated",
      data: { price: price },
      version: version
    )
    @event_store.append(event)
    product.update_price(price)
    product
  end

  def delete_product(id)
    product = find_aggregate(id)
    raise "Product #{id} not found" unless product

    version = product.version + 1
    event = Event.new(
      aggregate_id: id.to_s,
      event_type: "ProductDeleted",
      data: {},
      version: version
    )
    @event_store.append(event)
    @mutex.synchronize { @aggregates.delete(id) }
    product
  end

  def get_product(id)
    @mutex.synchronize { @aggregates[id] }
  end

  def all_products
    @mutex.synchronize { @aggregates.values.map(&:to_h) }
  end

  private

  def find_aggregate(id)
    @mutex.synchronize { @aggregates[id] }
  end
end
