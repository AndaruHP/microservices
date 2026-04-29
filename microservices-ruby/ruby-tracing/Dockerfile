FROM ruby:3.3-slim

WORKDIR /app

COPY Gemfile Gemfile.lock* ./
RUN bundle install

COPY . .

EXPOSE 8092

CMD ["bundle", "exec", "ruby", "app.rb", "-o", "0.0.0.0", "-p", "8092"]
