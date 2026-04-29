package com.example.reactive.repository;

import com.example.reactive.model.User;
import org.springframework.data.r2dbc.repository.Query;
import org.springframework.data.repository.reactive.ReactiveCrudRepository;
import reactor.core.publisher.Flux;
import reactor.core.publisher.Mono;

public interface UserRepository extends ReactiveCrudRepository<User, Long> {
    Mono<User> findByName(String name);

    Flux<User> findByEmailContaining(String keyword);

    @Query("SELECT * FROM users WHERE name ILIKE :pattern")
    Flux<User> searchByName(String pattern);
}
