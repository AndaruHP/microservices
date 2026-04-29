class Product
  attr_accessor :id, :name, :price, :category

  def initialize(id: nil, name:, price:, category: nil)
    @id = id
    @name = name
    @price = price
    @category = category
  end

  def to_h
    {
      id: @id,
      name: @name,
      price: @price,
      category: @category
    }
  end
end
