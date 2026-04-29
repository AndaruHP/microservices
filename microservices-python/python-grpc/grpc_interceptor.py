import grpc


class GrpcInterceptor(grpc.ServerInterceptor):
    def intercept_service(self, continuation, handler_call_details):
        method = handler_call_details.method
        print(f"[Interceptor] Called: {method}")
        return continuation(handler_call_details)
