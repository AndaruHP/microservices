package com.example.saga.repository;

import com.example.saga.model.OutboxEvent;
import com.example.saga.model.EventStatus;
import org.springframework.data.jpa.repository.JpaRepository;
import java.util.List;

public interface OutboxRepository extends JpaRepository<OutboxEvent, Long> {
    List<OutboxEvent> findByStatus(EventStatus status);
}
