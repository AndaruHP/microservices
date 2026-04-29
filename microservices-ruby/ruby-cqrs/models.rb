class Product
  attr_reader :id, :name, :price, :version

  def initialize(id:, name:, price:)
    @id = id
    @name = name
    @price = price
    @version = 1
  end

  def update_name(name)
    @name = name
    @version += 1
  end

  def update_price(price)
    @price = price
    @version += 1
  end

  def to_h
    { id: @id, name: @name, price: @price, version: @version }
  end
end
