# =========================================================================
# TOPIC: Deploying to a Web Server
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#deploying-to-a-web-server
#
# The server you get from "flask run" (the Werkzeug development
# server) is meant for LOCAL DEVELOPMENT ONLY - it is not designed to
# be secure, stable, or efficient enough for real traffic. Before your
# app goes live it needs to run behind a real WSGI/ASGI production
# server.
#
# This file is a REFERENCE describing how to deploy, not a runnable
# demo on its own, since production deployment involves other tools
# (a WSGI server, and usually a reverse proxy) rather than "flask run".
# =========================================================================

from flask import Flask

app = Flask(__name__)


@app.route("/")
def index():
    return "In production, a real WSGI server serves this app - not flask run."


# -------------------------------------------------------------------------
# OPTION 1: A SELF-HOSTED WSGI SERVER (example: Waitress)
# -------------------------------------------------------------------------
# Install it:
#     $ pip install waitress
#
# Then, instead of "flask run", start the app with Waitress. Save this
# next snippet as its own tiny script (e.g. serve.py) alongside this
# file:
#
#     from waitress import serve
#     from advanced_09_deploying_to_a_web_server import app
#
#     serve(app, host="0.0.0.0", port=8080)
#
# Then run:
#     $ python serve.py
#
# Other popular production WSGI servers include Gunicorn (Linux/macOS)
# and mod_wsgi (Apache integration).
#
# -------------------------------------------------------------------------
# OPTION 2: A HOSTING PLATFORM (PaaS)
# -------------------------------------------------------------------------
# Many hosting platforms run a production WSGI server for you
# automatically once you point them at your Flask "app" object - you
# typically only need to provide a requirements.txt / dependency file
# and, occasionally, a small platform-specific config file.
#
# -------------------------------------------------------------------------
# WHY NOT JUST USE "flask run" IN PRODUCTION?
# -------------------------------------------------------------------------
#   - It is single-threaded by default and not tuned for concurrency.
#   - The interactive debugger (see basics_02_debug_mode.py), if left
#     on, would let visitors execute arbitrary code on your server.
#   - It lacks production features like proper process management,
#     graceful restarts, and hardened request parsing.
#
# See advanced_07_hooking_in_wsgi_middleware.py for how tools like
# ProxyFix fit into a typical production setup behind a reverse proxy.
