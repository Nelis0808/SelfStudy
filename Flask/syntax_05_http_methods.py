# =========================================================================
# TOPIC: HTTP Methods
# GROUP: Syntax
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#http-methods
#
# By default a route only answers GET requests. Real applications often
# need to handle different HTTP methods differently (e.g. GET to show a
# form, POST to submit it).
# =========================================================================

from flask import Flask, request

app = Flask(__name__)


def do_the_login():
    return "Logging you in..."


def show_the_login_form():
    return "<form method='post'><input name='u'><input type='submit'></form>"


# METHOD 1: handle multiple methods in ONE function, branching on
# request.method. Pass the allowed methods as a list to the "methods"
# argument of @app.route().
@app.route("/login", methods=["GET", "POST"])
def login():
    if request.method == "POST":
        return do_the_login()
    else:
        return show_the_login_form()


# METHOD 2: split each method into its OWN function using the
# shortcut decorators @app.get() and @app.post() (Flask also provides
# @app.put(), @app.delete(), @app.patch()). Both functions below answer
# requests to the SAME URL, but only one per HTTP method.
@app.get("/login2")
def login2_get():
    return show_the_login_form()


@app.post("/login2")
def login2_post():
    return do_the_login()


# -------------------------------------------------------------------------
# AUTOMATIC METHODS
# -------------------------------------------------------------------------
# If a route accepts GET, Flask automatically adds support for HEAD and
# handles it per the HTTP spec (identical to GET but without a body).
# OPTIONS is also implemented automatically for every route, listing
# which methods it supports.
#
# Run with:
#     $ flask --app syntax_05_http_methods run
#
#   GET  /login   -> shows the form
#   POST /login   -> "Logging you in..."
#   GET  /login2  -> shows the form
#   POST /login2  -> "Logging you in..."
