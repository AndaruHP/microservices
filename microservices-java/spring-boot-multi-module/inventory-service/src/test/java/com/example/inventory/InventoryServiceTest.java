package com.example.inventory;

import com.example.inventory.model.Inventory;
import com.example.inventory.repository.InventoryRepository;
import com.example.inventory.service.InventoryService;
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
class InventoryServiceTest {

    @Mock
    private InventoryRepository inventoryRepository;

    private InventoryService inventoryService;

    @BeforeEach
    void setUp() {
        inventoryService = new InventoryService(inventoryRepository);
    }

    @Test
    void createInventory_shouldSetAvailabilityAndSave() {
        Inventory item = new Inventory();
        item.setItem("Laptop");
        item.setQuantity(10);

        Inventory saved = new Inventory();
        saved.setId(1L);
        saved.setItem("Laptop");
        saved.setQuantity(10);
        saved.setAvailable(true);

        when(inventoryRepository.save(any(Inventory.class))).thenReturn(saved);

        Inventory created = inventoryService.createInventory(item);

        assertNotNull(created.getId());
        assertTrue(created.isAvailable());
        assertEquals("Laptop", created.getItem());
        assertEquals(10, created.getQuantity());
        verify(inventoryRepository).save(any(Inventory.class));
    }

    @Test
    void createInventory_shouldMarkUnavailableWhenZeroQuantity() {
        Inventory item = new Inventory();
        item.setItem("Phone");
        item.setQuantity(0);

        Inventory saved = new Inventory();
        saved.setId(1L);
        saved.setItem("Phone");
        saved.setQuantity(0);
        saved.setAvailable(false);

        when(inventoryRepository.save(any(Inventory.class))).thenReturn(saved);

        Inventory created = inventoryService.createInventory(item);

        assertFalse(created.isAvailable());
        assertEquals(0, created.getQuantity());
    }

    @Test
    void getInventoryByItem_shouldReturnInventory() {
        Inventory item = new Inventory();
        item.setItem("Tablet");
        item.setQuantity(5);

        when(inventoryRepository.findByItem("Tablet")).thenReturn(Optional.of(item));

        Optional<Inventory> found = inventoryService.getInventoryByItem("Tablet");

        assertTrue(found.isPresent());
        assertEquals("Tablet", found.get().getItem());
        assertEquals(5, found.get().getQuantity());
    }

    @Test
    void getInventoryByItem_shouldReturnEmptyForNonExistent() {
        when(inventoryRepository.findByItem("NonExistent")).thenReturn(Optional.empty());

        Optional<Inventory> found = inventoryService.getInventoryByItem("NonExistent");
        assertTrue(found.isEmpty());
    }

    @Test
    void reduceStock_shouldDecreaseQuantity() {
        Inventory item = new Inventory();
        item.setItem("Monitor");
        item.setQuantity(10);

        when(inventoryRepository.findByItem("Monitor")).thenReturn(Optional.of(item));
        when(inventoryRepository.save(any(Inventory.class))).thenAnswer(inv -> inv.getArgument(0));

        Inventory reduced = inventoryService.reduceStock("Monitor", 3);

        assertEquals(7, reduced.getQuantity());
        assertTrue(reduced.isAvailable());
    }

    @Test
    void reduceStock_shouldMarkUnavailableWhenQuantityReachesZero() {
        Inventory item = new Inventory();
        item.setItem("Keyboard");
        item.setQuantity(2);

        when(inventoryRepository.findByItem("Keyboard")).thenReturn(Optional.of(item));
        when(inventoryRepository.save(any(Inventory.class))).thenAnswer(inv -> inv.getArgument(0));

        Inventory reduced = inventoryService.reduceStock("Keyboard", 2);

        assertEquals(0, reduced.getQuantity());
        assertFalse(reduced.isAvailable());
    }

    @Test
    void reduceStock_shouldThrowForNonExistentItem() {
        when(inventoryRepository.findByItem("NonExistent")).thenReturn(Optional.empty());

        assertThrows(RuntimeException.class, () ->
            inventoryService.reduceStock("NonExistent", 1)
        );
    }

    @Test
    void reduceStock_shouldThrowForInsufficientStock() {
        Inventory item = new Inventory();
        item.setItem("Mouse");
        item.setQuantity(2);

        when(inventoryRepository.findByItem("Mouse")).thenReturn(Optional.of(item));

        assertThrows(RuntimeException.class, () ->
            inventoryService.reduceStock("Mouse", 5)
        );
    }

    @Test
    void getAllInventory_shouldReturnAllItems() {
        Inventory item1 = new Inventory();
        item1.setItem("Mouse");
        item1.setQuantity(20);

        Inventory item2 = new Inventory();
        item2.setItem("Headset");
        item2.setQuantity(15);

        when(inventoryRepository.findAll()).thenReturn(List.of(item1, item2));

        List<Inventory> all = inventoryService.getAllInventory();

        assertEquals(2, all.size());
    }
}
