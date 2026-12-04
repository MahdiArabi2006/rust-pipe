import json
import os
import pika

HOST = os.getenv("RABBITMQ_HOST", "localhost")
PORT = int(os.getenv("RABBITMQ_AMQP_PORT", "5672"))
USER = os.getenv("RABBITMQ_USER", "guest")
PASSWORD = os.getenv("RABBITMQ_PASSWORD", "guest")
QUEUE = os.getenv("RABBITMQ_QUEUE", "pipe.queue")

credentials = pika.PlainCredentials(USER, PASSWORD)
params = pika.ConnectionParameters(
    host=HOST,
    port=PORT,
    credentials=credentials,
)

connection = pika.BlockingConnection(params)
channel = connection.channel()

channel.queue_declare(queue=QUEUE, durable=True)

messages = [
    # 1. Valid JSON payload
    {
        "type": "json",
        "payload": json.dumps({"id": 201, "source": "rabbitmq", "latency_ms": 18.5}),
    },
    # 2. Valid CSV payload
    {
        "type": "csv",
        "payload": "id,worker,status\n1,ingestor,ok\n2,parser,ok\n",
    },
    # 3. File path (object key inside MinIO `pipe-bucket`)
    {
        "type": "file_path",
        "path": "Bobby_Fischer_Teaches_Chess_by_Bobby_Fischer.pdf",
    },
    # 4. Unknown message type
    {
        "type": "xml",
        "payload": "<root/>",
    },
    # 5. Malformed JSON string
    "{ invalid_json_from_rabbitmq",
]

for index, msg in enumerate(messages):
    body = msg if isinstance(msg, str) else json.dumps(msg)
    channel.basic_publish(
        exchange="",
        routing_key=QUEUE,
        body=body.encode("utf-8"),
        properties=pika.BasicProperties(
            delivery_mode=2,  # persistent message
            content_type="application/json",
        ),
    )
    print(f"[{index}] Published to '{QUEUE}': {body}")

connection.close()