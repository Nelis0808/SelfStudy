import requests

# Using a real dependency (requests) so pip install actually has
# something to do — makes the caching difference in the README
# noticeable instead of instant either way.
print("This app uses the 'requests' library, installed via requirements.txt.")
print(f"requests version: {requests.__version__}")
print("Edit THIS message and rebuild — notice pip install stays cached.")
