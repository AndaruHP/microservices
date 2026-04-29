package main

import (
	"context"
	"fmt"
	"io"
	"log/slog"
	"net"
	"os"
	"os/signal"
	"sync"
	"syscall"

	"github.com/gin-gonic/gin"
	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/reflection"
	"google.golang.org/grpc/status"
)

type Order struct {
	ID       string
	Customer string
	Item     string
	Quantity int32
	Price    float64
}

type CreateOrderRequest struct {
	Customer string
	Item     string
	Quantity int32
	Price    float64
}

type CreateOrderResponse struct {
	Order   *Order
	Message string
}

type GetOrdersRequest struct {
	Customer string
}

type StreamOrderRequest struct {
	Customer string
}

type OrderListResponse struct {
	Orders []*Order
}

type OrderStore struct {
	mu     sync.RWMutex
	orders []Order
}

func NewOrderStore() *OrderStore {
	return &OrderStore{
		orders: make([]Order, 0),
	}
}

func (s *OrderStore) Add(order Order) {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.orders = append(s.orders, order)
}

func (s *OrderStore) GetByCustomer(customer string) []Order {
	s.mu.RLock()
	defer s.mu.RUnlock()
	var result []Order
	for _, o := range s.orders {
		if o.Customer == customer {
			result = append(result, o)
		}
	}
	return result
}

type OrderGRPCServer struct {
	store *OrderStore
}

func (s *OrderGRPCServer) Register(server *grpc.Server) {
	RegisterOrderServiceServer(server, s)
	reflection.Register(server)
}

func (s *OrderGRPCServer) CreateOrder(ctx context.Context, req *CreateOrderRequest) (*CreateOrderResponse, error) {
	order := Order{
		ID:       fmt.Sprintf("ord-%d", 0),
		Customer: req.Customer,
		Item:     req.Item,
		Quantity: req.Quantity,
		Price:    req.Price,
	}

	s.store.Add(order)

	slog.Info("order created", "id", order.ID, "customer", order.Customer)

	return &CreateOrderResponse{
		Order:   &order,
		Message: "order created successfully",
	}, nil
}

func (s *OrderGRPCServer) GetOrders(req *GetOrdersRequest, stream OrderService_GetOrdersServer) error {
	orders := s.store.GetByCustomer(req.Customer)
	for _, order := range orders {
		if err := stream.Send(&order); err != nil {
			return err
		}
	}
	return nil
}

func (s *OrderGRPCServer) StreamOrders(req *StreamOrderRequest, stream OrderService_StreamOrdersServer) error {
	orders := s.store.GetByCustomer(req.Customer)
	for _, order := range orders {
		if err := stream.Send(&order); err != nil {
			return err
		}
	}
	return nil
}

func (s *OrderGRPCServer) BulkCreate(stream OrderService_BulkCreateServer) error {
	var orders []*Order
	for {
		req, err := stream.Recv()
		if err != nil {
			if err == io.EOF {
				break
			}
			return status.Errorf(codes.Unknown, "error receiving: %v", err)
		}
		order := Order{
			ID:       fmt.Sprintf("ord-%d", 0),
			Customer: req.Customer,
			Item:     req.Item,
			Quantity: req.Quantity,
			Price:    req.Price,
		}
		s.store.Add(order)
		orders = append(orders, &order)
	}
	return stream.SendAndClose(&OrderListResponse{Orders: orders})
}

func (s *OrderGRPCServer) Chat(stream OrderService_ChatServer) error {
	for {
		order, err := stream.Recv()
		if err != nil {
			if err == io.EOF {
				return nil
			}
			return status.Errorf(codes.Unknown, "error receiving: %v", err)
		}

		slog.Info("chat message", "customer", order.Customer, "item", order.Item)

		response := &Order{
			ID:       fmt.Sprintf("resp-%d", 0),
			Customer: order.Customer,
			Item:     fmt.Sprintf("ACK: %s", order.Item),
			Quantity: order.Quantity,
			Price:    order.Price,
		}

		if err := stream.Send(response); err != nil {
			return err
		}
	}
}

type OrderService_GetOrdersServer interface {
	Send(*Order) error
	grpc.ServerStream
}

type OrderService_StreamOrdersServer interface {
	Send(*Order) error
	grpc.ServerStream
}

type OrderService_BulkCreateServer interface {
	SendAndClose(*OrderListResponse) error
	Recv() (*CreateOrderRequest, error)
	grpc.ServerStream
}

type OrderService_ChatServer interface {
	Send(*Order) error
	Recv() (*Order, error)
	grpc.ServerStream
}

type orderServiceServer struct {
	impl OrderServiceServer
}

type OrderServiceServer interface {
	CreateOrder(context.Context, *CreateOrderRequest) (*CreateOrderResponse, error)
	GetOrders(*GetOrdersRequest, OrderService_GetOrdersServer) error
	StreamOrders(*StreamOrderRequest, OrderService_StreamOrdersServer) error
	BulkCreate(OrderService_BulkCreateServer) error
	Chat(OrderService_ChatServer) error
}

func RegisterOrderServiceServer(s *grpc.Server, impl *OrderGRPCServer) {
	s.RegisterService(&OrderService_ServiceDesc, impl)
}

var OrderService_ServiceDesc = grpc.ServiceDesc{
	ServiceName: "order.OrderService",
	HandlerType: (*OrderServiceServer)(nil),
	Methods: []grpc.MethodDesc{
		{
			MethodName: "CreateOrder",
			Handler: func(srv interface{}, ctx context.Context, dec func(interface{}) error, interceptor grpc.UnaryServerInterceptor) (interface{}, error) {
				in := new(CreateOrderRequest)
				if err := dec(in); err != nil {
					return nil, err
				}
				if interceptor == nil {
					return srv.(*OrderGRPCServer).CreateOrder(ctx, in)
				}
				info := &grpc.UnaryServerInfo{Server: srv, FullMethod: "order.OrderService/CreateOrder"}
				handler := func(ctx context.Context, req interface{}) (interface{}, error) {
					return srv.(*OrderGRPCServer).CreateOrder(ctx, req.(*CreateOrderRequest))
				}
				return interceptor(ctx, in, info, handler)
			},
		},
	},
	Streams: []grpc.StreamDesc{
		{
			StreamName:    "GetOrders",
			Handler:       nil,
			ServerStreams: true,
		},
		{
			StreamName:    "StreamOrders",
			Handler:       nil,
			ServerStreams: true,
		},
		{
			StreamName:    "BulkCreate",
			Handler:       nil,
			ClientStreams: true,
		},
		{
			StreamName:    "Chat",
			Handler:       nil,
			ServerStreams: true,
			ClientStreams: true,
		},
	},
	Metadata: "proto/order.proto",
}

type OrderRESTHandler struct {
	store *OrderStore
}

func NewOrderRESTHandler(store *OrderStore) *OrderRESTHandler {
	return &OrderRESTHandler{store: store}
}

func (h *OrderRESTHandler) RegisterRoutes(r *gin.Engine) {
	api := r.Group("/api")
	api.POST("/orders", h.CreateOrder)
	api.GET("/orders/:customer", h.GetOrdersByCustomer)
}

type RESTCreateOrderRequest struct {
	Customer string  `json:"customer" binding:"required"`
	Item     string  `json:"item" binding:"required"`
	Quantity int32   `json:"quantity" binding:"required"`
	Price    float64 `json:"price" binding:"required"`
}

func (h *OrderRESTHandler) CreateOrder(c *gin.Context) {
	var req RESTCreateOrderRequest
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	order := Order{
		ID:       fmt.Sprintf("ord-rest-%d", 0),
		Customer: req.Customer,
		Item:     req.Item,
		Quantity: req.Quantity,
		Price:    req.Price,
	}

	h.store.Add(order)

	c.JSON(201, gin.H{
		"id":       order.ID,
		"customer": order.Customer,
		"item":     order.Item,
		"quantity": order.Quantity,
		"price":    order.Price,
		"message":  "order created successfully",
	})
}

func (h *OrderRESTHandler) GetOrdersByCustomer(c *gin.Context) {
	customer := c.Param("customer")
	orders := h.store.GetByCustomer(customer)
	if orders == nil {
		orders = []Order{}
	}
	c.JSON(200, gin.H{
		"customer": customer,
		"orders":   orders,
		"count":    len(orders),
	})
}

func loggingInterceptor() grpc.UnaryServerInterceptor {
	return func(ctx context.Context, req interface{}, info *grpc.UnaryServerInfo, handler grpc.UnaryHandler) (interface{}, error) {
		resp, err := handler(ctx, req)
		slog.Info("gRPC call", "method", info.FullMethod, "error", err)
		return resp, err
	}
}

func streamLoggingInterceptor() grpc.StreamServerInterceptor {
	return func(srv interface{}, ss grpc.ServerStream, info *grpc.StreamServerInfo, handler grpc.StreamHandler) error {
		err := handler(srv, ss)
		slog.Info("gRPC stream", "method", info.FullMethod, "error", err)
		return err
	}
}

func main() {
	store := NewOrderStore()

	grpcServer := grpc.NewServer(
		grpc.UnaryInterceptor(loggingInterceptor()),
		grpc.StreamInterceptor(streamLoggingInterceptor()),
	)

	orderServer := &OrderGRPCServer{store: store}
	orderServer.Register(grpcServer)

	go func() {
		lis, err := net.Listen("tcp", ":9090")
		if err != nil {
			slog.Error("failed to listen", "error", err)
			os.Exit(1)
		}
		slog.Info("gRPC server starting on :9090")
		if err := grpcServer.Serve(lis); err != nil {
			slog.Error("gRPC server error", "error", err)
			os.Exit(1)
		}
	}()

	go func() {
		r := gin.Default()
		restHandler := NewOrderRESTHandler(store)
		restHandler.RegisterRoutes(r)
		slog.Info("REST gateway starting on :8083")
		if err := r.Run(":8083"); err != nil {
			slog.Error("REST server error", "error", err)
			os.Exit(1)
		}
	}()

	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	slog.Info("shutting down...")
	grpcServer.GracefulStop()
}
