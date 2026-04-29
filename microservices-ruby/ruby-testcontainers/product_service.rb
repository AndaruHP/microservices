require_relative "models"
require_relative "repository"

class ProductService
  def initialize(repository = nil)
    @repository = repository || Repository.new
  end

  def create_product(attrs)
    product = Product.new(
      name: attrs["name"],
      price: attrs["price"].to_f,
      category: attrs["category"]
    )
    @repository.save(product)
  end

  def get_product(id)
    @repository.find(id)
  end

  def update_product(id, attrs)
    product = @repository.find(id)
    return nil unless product

    product.name = attrs["name"] if attrs["name"]
    product.price = attrs["price"].to_f if attrs["price"]
    product.category = attrs["category"] if attrs["category"]
    @repository.save(product)
  end

  def delete_product(id)
    @repository.delete(id)
  end

  def list_products
    @repository.all
  end
end
