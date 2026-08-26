import socket
import uuid

# A random ID generated fresh each time this script runs, so you can
# see that each `docker run` is a distinct process/container, even
# though they all came from the same image.
run_id = uuid.uuid4().hex[:8]

print(f"Container hostname: {socket.gethostname()}")
print(f"This run's random ID: {run_id}")
print("Run this image again and both values will differ.")
