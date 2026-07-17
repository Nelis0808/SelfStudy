# =========================================================================
# TOPIC: Routing
# GROUP: Syntax
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#routing
#
# Modern web apps use meaningful URLs to help users find and remember
# pages. The @app.route() decorator is the core piece of Flask syntax
# that binds a URL rule to the Python function that should handle it.
# =========================================================================

from flask import Flask

app = Flask(__name__)


# A route decorator can be stacked directly above a plain function.
# Whenever someone requests "/", index() runs.
@app.route("/")
def index():
    return "Index Page"


# You can register as many routes as you like - each one is completely
# independent and can point at its own function.
@app.route("/hello")
def hello():
    return "Hello, World"


# -------------------------------------------------------------------------
# You are not limited to one rule per function either - stacking two
# @app.route() decorators on the same function means BOTH URLs call it.
# -------------------------------------------------------------------------
@app.route("/greet")
@app.route("/greet/again")
def greet():
    return "Greetings via either /greet or /greet/again"


# Run with:
#     $ flask --app syntax_01_routing run
#
# See also:
#   syntax_02_variable_rules.py          - dynamic URL segments
#   syntax_03_unique_urls_redirection.py - trailing slash behavior
#   syntax_04_url_building.py            - generating URLs with url_for()
#   syntax_05_http_methods.py            - GET/POST/etc. per route
