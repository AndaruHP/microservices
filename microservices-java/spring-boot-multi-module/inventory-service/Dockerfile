FROM eclipse-temurin:21-jre-alpine
COPY target/*.jar app.jar
EXPOSE 8095
ENTRYPOINT ["java", "-jar", "/app.jar"]
