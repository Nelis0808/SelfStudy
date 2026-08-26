import platform

print("Hello from inside a Docker container!")
print(f"Python version: {platform.python_version()}")
print("This process has no idea your host machine even exists.")
