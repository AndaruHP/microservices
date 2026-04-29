package com.example.inventory.service;

import com.example.inventory.model.Inventory;
import com.example.inventory.repository.InventoryRepository;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;
import java.util.Optional;

@Service
@RequiredArgsConstructor
@Slf4j
public class InventoryService {

    private final InventoryRepository inventoryRepository;

    @Transactional
    public Inventory createInventory(Inventory item) {
        item.setAvailable(item.getQuantity() > 0);
        Inventory saved = inventoryRepository.save(item);
        log.info("Inventory created: item={}, quantity={}", saved.getItem(), saved.getQuantity());
        return saved;
    }

    @Transactional(readOnly = true)
    public Optional<Inventory> getInventoryByItem(String item) {
        return inventoryRepository.findByItem(item);
    }

    @Transactional
    public Inventory reduceStock(String item, int quantity) {
        Inventory inv = getInventoryByItem(item)
            .orElseThrow(() -> new RuntimeException("Item not found: " + item));
        if (inv.getQuantity() < quantity) {
            throw new RuntimeException("Insufficient stock: " + item);
        }
        inv.setQuantity(inv.getQuantity() - quantity);
        inv.setAvailable(inv.getQuantity() > 0);
        log.info("Stock reduced: item={}, new quantity={}", item, inv.getQuantity());
        return inventoryRepository.save(inv);
    }

    @Transactional(readOnly = true)
    public List<Inventory> getAllInventory() {
        return inventoryRepository.findAll();
    }

    @Transactional
    public Inventory updateInventory(Long id, Inventory item) {
        Inventory existing = inventoryRepository.findById(id)
            .orElseThrow(() -> new RuntimeException("Inventory not found: " + id));
        existing.setItem(item.getItem());
        existing.setQuantity(item.getQuantity());
        existing.setAvailable(existing.getQuantity() > 0);
        return inventoryRepository.save(existing);
    }

    @Transactional
    public void deleteInventory(Long id) {
        inventoryRepository.deleteById(id);
    }
}
