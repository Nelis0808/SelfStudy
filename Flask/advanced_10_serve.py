# Imports advanced_10 and sets up a WSGIApplication

from waitress import serve
from advanced_10 import app

serve(app, host="0.0.0.0", port=8080)