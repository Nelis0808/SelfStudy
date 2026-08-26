import requests

print("This runs in the final, slim image.")
print(f"requests is still available: {requests.__version__}")
print("But compilers, build tools, and pip's cache are NOT in this image —")
print("they only existed in the throwaway 'builder' stage.")
