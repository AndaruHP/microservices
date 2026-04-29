FROM golang:1.22-alpine AS builder
WORKDIR /app
COPY ../shared/go.mod ../shared/go.sum ./shared/
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 GOOS=linux go build -o app .

FROM alpine:latest
RUN apk --no-cache add ca-certificates
WORKDIR /root/
COPY --from=builder /app/app .
EXPOSE 8095
CMD ["./app"]
