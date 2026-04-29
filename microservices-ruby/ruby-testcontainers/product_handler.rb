require "json"
require_relative "product_service"

class ProductHandler
  def self.register(app, logger)
    service = ProductService.new

    app.post "/products" do
      content_type :json
      begin
        body = JSON.parse(request.body.read)
        required = %w[name price]
        missing = required.reject { |f| body[f] }
        if missing.any?
          status 400
          return { error: "Missing required fields", fields: missing }.to_json
        end

        product = service.create_product(body)
        logger.info "Product created: id=#{product.id}"
        status 201
        product.to_h.to_json
      rescue JSON::ParserError
        status 400
        { error: "Invalid JSON" }.to_json
      rescue => e
        logger.error "Failed to create product: #{e.message}"
        status 500
        { error: "Internal Server Error" }.to_json
      end
    end

    app.get "/products/:id" do
      content_type :json
      product = service.get_product(params[:id])
      if product
        product.to_h.to_json
      else
        status 404
        { error: "Product not found", id: params[:id] }.to_json
      end
    end

    app.put "/products/:id" do
      content_type :json
      begin
        body = JSON.parse(request.body.read)
        product = service.update_product(params[:id], body)
        if product
          product.to_h.to_json
        else
          status 404
          { error: "Product not found", id: params[:id] }.to_json
        end
      rescue JSON::ParserError
        status 400
        { error: "Invalid JSON" }.to_json
      end
    end

    app.delete "/products/:id" do
      content_type :json
      result = service.delete_product(params[:id])
      if result
        { message: "Product deleted", id: params[:id] }.to_json
      else
        status 404
        { error: "Product not found", id: params[:id] }.to_json
      end
    end

    app.get "/products" do
      content_type :json
      products = service.list_products
      { products: products.map(&:to_h) }.to_json
    end
  end
end
