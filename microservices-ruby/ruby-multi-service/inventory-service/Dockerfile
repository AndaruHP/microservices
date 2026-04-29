FROM ruby:3.3-slim

WORKDIR /app

COPY Gemfile Gemfile.lock* ./
RUN bundle install

COPY shared/ ./shared/
COPY inventory-service/ ./

EXPOSE 8095

CMD ["bundle", "exec", "ruby", "app.rb", "-o", "0.0.0.0", "-p", "8095"]
