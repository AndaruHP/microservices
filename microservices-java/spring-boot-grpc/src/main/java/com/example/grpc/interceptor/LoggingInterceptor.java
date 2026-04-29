package com.example.grpc.interceptor;

import io.grpc.ForwardingServerCallListener.SimpleForwardingServerCallListener;
import io.grpc.Metadata;
import io.grpc.ServerCall;
import io.grpc.ServerCallHandler;
import io.grpc.ServerInterceptor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Component;

@Component
@Slf4j
public class LoggingInterceptor implements ServerInterceptor {

    @Override
    public <ReqT, RespT> ServerCall.Listener<ReqT> interceptCall(
            ServerCall<ReqT, RespT> call,
            Metadata headers,
            ServerCallHandler<ReqT, RespT> next) {

        log.info("gRPC call: method={}, headers={}", call.getMethodDescriptor().getFullMethodName(), headers);

        ServerCall.Listener<ReqT> listener = next.startCall(call, headers);

        return new SimpleForwardingServerCallListener<>(listener) {
            @Override
            public void onHalfClose() {
                log.info("gRPC call completed: {}", call.getMethodDescriptor().getFullMethodName());
                super.onHalfClose();
            }

            @Override
            public void onCancel() {
                log.warn("gRPC call cancelled: {}", call.getMethodDescriptor().getFullMethodName());
                super.onCancel();
            }
        };
    }
}
