from confluent_kafka import Producer
import socket
import json

TOPIC = "test"
BOOTSTRAP_SERVERS = ["localhost:9092"]

conf = {'bootstrap.servers': 'localhost:9092',
        'client.id': socket.gethostname()
        }

producer = Producer(conf)

messages = [
    # 1. Raw JSON payload
    {
        "type": "json",
        "payload": json.dumps({"id": 101, "metric": "cpu_load", "value": 0.74}),
    },
    # 2. Raw CSV payload
    {
        "type": "csv",
        "payload": "id,service,latency_ms\n1,auth,12.4\n2,billing,34.1\n",
    },
    # 3. File path (JSON)
    {
        "type": "file_path",
        "path": "/tmp/pipe_test/sample.json",
    },
    # 4. File path (CSV)
    {
        "type": "file_path",
        "path": "/tmp/pipe_test/sample.csv",
    },
    # 5. Unsupported extension
    {
        "type": "file_path",
        "path": "/tmp/pipe_test/notes.txt",
    },
    # 6. Unknown message type
    {
        "type": "xml",
        "payload": "<root/>",
    },
    # 7. Malformed JSON string
    "{ broken_json",
]

def acked(err, msg):
    if err is not None:
        print("Failed to deliver message: %s: %s" % (str(msg), str(err)))
    else:
        print("Message produced: %s" % (str(msg)))


for index, message in enumerate(messages):
    raw_value = message if isinstance(message, str) else json.dumps(message)
    producer.produce(TOPIC,
                     key=f"{index}".encode("utf-8"),
                     value=raw_value.encode("utf-8"),
                     callback=acked
                    )
    producer.poll(0)
    
producer.flush()
producer.close()