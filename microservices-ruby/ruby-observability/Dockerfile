FROM ruby:3.3-slim

WORKDIR /app

COPY Gemfile Gemfile.lock* ./
RUN bundle install

COPY . .

EXPOSE 8091

CMD ["bundle", "exec", "ruby", "app.rb", "-o", "0.0.0.0", "-p", "8091"]
