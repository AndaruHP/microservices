package com.example.order;

import com.example.order.model.Order;
import com.example.order.repository.OrderRepository;
import com.example.order.service.OrderService;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.util.List;
import java.util.Optional;

import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.*;

@ExtendWith(MockitoExtension.class)
class OrderServiceTest {

    @Mock
    private OrderRepository orderRepository;

    private OrderService orderService;

    @BeforeEach
    void setUp() {
        orderService = new OrderService(orderRepository);
    }

    @Test
    void createOrder_shouldSetStatusAndSave() {
        Order order = new Order();
        order.setCustomerName("John Doe");
        order.setItem("Laptop");
        order.setQuantity(1);
        order.setTotalAmount(999.99);

        Order saved = new Order();
        saved.setId(1L);
        saved.setCustomerName("John Doe");
        saved.setItem("Laptop");
        saved.setQuantity(1);
        saved.setTotalAmount(999.99);
        saved.setStatus("CREATED");

        when(orderRepository.save(any(Order.class))).thenReturn(saved);

        Order created = orderService.createOrder(order);

        assertNotNull(created.getId());
        assertEquals("CREATED", created.getStatus());
        assertEquals("John Doe", created.getCustomerName());
        assertEquals("Laptop", created.getItem());
        assertEquals(1, created.getQuantity());
        assertEquals(999.99, created.getTotalAmount());
        verify(orderRepository).save(any(Order.class));
    }

    @Test
    void getOrderById_shouldReturnOrder() {
        Order order = new Order();
        order.setId(1L);
        order.setCustomerName("Jane Doe");
        order.setItem("Phone");
        order.setQuantity(2);
        order.setTotalAmount(599.98);

        when(orderRepository.findById(1L)).thenReturn(Optional.of(order));

        Optional<Order> found = orderService.getOrderById(1L);

        assertTrue(found.isPresent());
        assertEquals(1L, found.get().getId());
        assertEquals("Jane Doe", found.get().getCustomerName());
    }

    @Test
    void getOrderById_shouldReturnEmptyForNonExistent() {
        when(orderRepository.findById(999L)).thenReturn(Optional.empty());

        Optional<Order> found = orderService.getOrderById(999L);
        assertTrue(found.isEmpty());
    }

    @Test
    void getAllOrders_shouldReturnAllOrders() {
        Order order1 = new Order();
        order1.setCustomerName("Alice");
        order1.setItem("Tablet");
        order1.setQuantity(1);
        order1.setTotalAmount(499.99);

        Order order2 = new Order();
        order2.setCustomerName("Bob");
        order2.setItem("Monitor");
        order2.setQuantity(2);
        order2.setTotalAmount(399.98);

        when(orderRepository.findAll()).thenReturn(List.of(order1, order2));

        List<Order> allOrders = orderService.getAllOrders();

        assertEquals(2, allOrders.size());
    }
}
