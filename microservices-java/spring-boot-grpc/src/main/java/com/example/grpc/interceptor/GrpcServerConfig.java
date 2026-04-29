package com.example.grpc.interceptor;

import io.grpc.ServerBuilder;
import net.devh.boot.grpc.server.serverfactory.GrpcServerConfigurer;
import org.springframework.context.annotation.Configuration;

@Configuration
public class GrpcServerConfig implements GrpcServerConfigurer {

    private final LoggingInterceptor loggingInterceptor;

    public GrpcServerConfig(LoggingInterceptor loggingInterceptor) {
        this.loggingInterceptor = loggingInterceptor;
    }

    @Override
    public void accept(ServerBuilder<?> serverBuilder) {
        serverBuilder.intercept(loggingInterceptor);
    }
}
