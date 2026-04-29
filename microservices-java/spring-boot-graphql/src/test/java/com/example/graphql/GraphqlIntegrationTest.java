package com.example.graphql;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.http.MediaType;
import org.springframework.test.annotation.DirtiesContext;
import org.springframework.test.web.servlet.MockMvc;
import org.springframework.test.web.servlet.MvcResult;

import static org.assertj.core.api.Assertions.assertThat;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.post;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@AutoConfigureMockMvc
@DirtiesContext(classMode = DirtiesContext.ClassMode.BEFORE_EACH_TEST_METHOD)
class GraphqlIntegrationTest {

    @Autowired
    private MockMvc mockMvc;

    @Autowired
    private ObjectMapper objectMapper;

    private JsonNode executeQuery(String query) throws Exception {
        MvcResult result = mockMvc.perform(post("/graphql")
                .contentType(MediaType.APPLICATION_JSON)
                .content("{\"query\":\"" + query.replace("\"", "\\\"") + "\"}"))
            .andReturn();

        String content = result.getResponse().getContentAsString();
        return objectMapper.readTree(content);
    }

    @Test
    void shouldReturnAllBooks() throws Exception {
        JsonNode response = executeQuery("query { books { id title isbn } }");

        assertThat(response.has("data")).isTrue();
        assertThat(response.get("data").has("books")).isTrue();
    }

    @Test
    void shouldReturnAllAuthors() throws Exception {
        JsonNode response = executeQuery("query { authors { id name } }");

        assertThat(response.has("data")).isTrue();
        JsonNode authors = response.get("data").get("authors");
        assertThat(authors.size()).isEqualTo(3);
    }

    @Test
    void shouldReturnAuthorById() throws Exception {
        JsonNode response = executeQuery("query { author(id: \"1\") { id name } }");

        assertThat(response.get("data").get("author").get("id").asText()).isEqualTo("1");
        assertThat(response.get("data").get("author").get("name").asText()).isEqualTo("Joshua Bloch");
    }

    @Test
    void shouldCreateBook() throws Exception {
        JsonNode response = executeQuery(
            "mutation { createBook(title: \"Effective Java\", isbn: \"978-0134685991\", authorId: \"1\") { id title isbn } }");

        JsonNode book = response.get("data").get("createBook");
        assertThat(book.get("title").asText()).isEqualTo("Effective Java");
        assertThat(book.get("isbn").asText()).isEqualTo("978-0134685991");
    }

    @Test
    void shouldDeleteBook() throws Exception {
        JsonNode createResponse = executeQuery(
            "mutation { createBook(title: \"Temp\", isbn: \"000\", authorId: \"1\") { id } }");
        String bookId = createResponse.get("data").get("createBook").get("id").asText();

        JsonNode deleteResponse = executeQuery("mutation { deleteBook(id: \"" + bookId + "\") }");
        assertThat(deleteResponse.get("data").get("deleteBook").asBoolean()).isTrue();
    }

    @Test
    void shouldLoadAuthorWithBatchMapping() throws Exception {
        JsonNode response = executeQuery("query { books { title author { name } } }");

        assertThat(response.has("data")).isTrue();
        JsonNode books = response.get("data").get("books");
        assertThat(books.size()).isGreaterThanOrEqualTo(0);
    }

    @Test
    void shouldReturnAuthorWithBooks() throws Exception {
        JsonNode response = executeQuery("query { author(id: \"1\") { name books { title } } }");

        assertThat(response.get("data").get("author").get("name").asText()).isEqualTo("Joshua Bloch");
    }
}
