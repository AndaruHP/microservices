class CommandHandler
  def initialize(aggregate_root)
    @aggregate_root = aggregate_root
  end

  def create_product(id, name, price)
    validate_name(name)
    validate_price(price)
    @aggregate_root.create_product(id, name, price)
  end

  def update_product_name(id, name)
    validate_name(name)
    @aggregate_root.update_product_name(id, name)
  end

  def update_product_price(id, price)
    validate_price(price)
    @aggregate_root.update_product_price(id, price)
  end

  def delete_product(id)
    @aggregate_root.delete_product(id)
  end

  private

  def validate_name(name)
    raise "Name cannot be empty" if name.nil? || name.strip.empty?
  end

  def validate_price(price)
    price = Float(price)
    raise "Price must be non-negative" if price < 0
  rescue ArgumentError
    raise "Invalid price format"
  end
end
