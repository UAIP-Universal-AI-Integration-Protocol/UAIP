-- Extend managed adapter kinds with grpc/coap/bacnet/can.

ALTER TABLE adapter_instances
    DROP CONSTRAINT IF EXISTS adapter_instances_kind_check;

ALTER TABLE adapter_instances
    ADD CONSTRAINT adapter_instances_kind_check CHECK (
        kind IN (
            'http', 'websocket', 'mqtt', 'modbus', 'opcua', 'webrtc',
            'kafka', 'amqp', 'grpc', 'coap', 'bacnet', 'can'
        )
    );
