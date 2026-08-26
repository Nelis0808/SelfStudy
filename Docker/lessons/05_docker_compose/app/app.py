import time
import redis

# "redis" here is NOT localhost — it's the service name from
# docker-compose.yml. Compose sets up an internal network where
# containers can reach each other by service name, like a hostname.
r = redis.Redis(host="redis", port=6379, decode_responses=True)

# Retry loop: the redis container might take a second longer to start
# than this one. In real projects you'd use a proper healthcheck
# instead, but this keeps the lesson to one file.
for attempt in range(10):
    try:
        r.ping()
        break
    except redis.exceptions.ConnectionError:
        print(f"Waiting for redis... (attempt {attempt + 1})")
        time.sleep(1)

count = r.incr("visits")
print(f"This container has talked to Redis. Visit count so far: {count}")
print("Run 'docker compose up' again (without --build) and this number")
print("keeps climbing — Redis's data survives the app container restarting,")
print("because it's on its own volume.")
