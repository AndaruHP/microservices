class SharedModel
  attr_reader :id, :created_at

  def initialize(id: nil, created_at: nil)
    @id = id
    @created_at = created_at || Time.now.utc.iso8601
  end

  def to_h
    { id: @id, created_at: @created_at }
  end
end

class Order < SharedModel
  attr_reader :customer, :product, :quantity, :status

  def initialize(id: nil, customer:, product:, quantity:, status: "created", created_at: nil)
    super(id: id, created_at: created_at)
    @customer = customer
    @product = product
    @quantity = quantity
    @status = status
  end

  def to_h
    super.merge({
      customer: @customer,
      product: @product,
      quantity: @quantity,
      status: @status
    })
  end
end

class InventoryItem < SharedModel
  attr_reader :product, :quantity, :warehouse

  def initialize(id: nil, product:, quantity:, warehouse: "main", created_at: nil)
    super(id: id, created_at: created_at)
    @product = product
    @quantity = quantity
    @warehouse = warehouse
  end

  def to_h
    super.merge({
      product: @product,
      quantity: @quantity,
      warehouse: @warehouse
    })
  end
end
