package com.example.testcontainers.service;

import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Service;
import org.springframework.web.client.HttpClientErrorException;
import org.springframework.web.client.RestTemplate;
import org.springframework.http.ResponseEntity;

import java.util.Map;

@Service
@Slf4j
public class ExternalCatalogService {

    private final RestTemplate restTemplate;
    private final String catalogUrl;

    public ExternalCatalogService(@Value("${catalog.url:http://localhost:8093}") String catalogUrl) {
        this.restTemplate = new RestTemplate();
        this.catalogUrl = catalogUrl;
    }

    public Map<String, Object> getCatalogProduct(String sku) {
        log.info("Fetching catalog product: {} from {}", sku, catalogUrl);
        try {
            ResponseEntity<Map> response = restTemplate.getForEntity(
                catalogUrl + "/api/catalog/" + sku, Map.class);
            return response.getBody();
        } catch (HttpClientErrorException.NotFound e) {
            log.warn("Catalog product not found: {}", sku);
            return null;
        } catch (Exception e) {
            log.error("Failed to fetch catalog product: {}", sku, e);
            throw new RuntimeException("Catalog service unavailable", e);
        }
    }
}
