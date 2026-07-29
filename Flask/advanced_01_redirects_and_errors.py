# =========================================================================
# TOPIC: Redirects and Errors
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#redirects-and-errors
#
# redirect() sends the visitor's browser to a different URL.
# abort() stops handling a request early and returns an HTTP error
# status code immediately.
# errorhandler() lets you customize what page is shown for a given
# error code, instead of Flask's default plain black-and-white page.
# =========================================================================

from flask import Flask, abort, redirect, url_for, render_template_string

app = Flask(__name__)


@app.route("/")
def index():
    # redirect(url_for(...)) sends the browser's next request to the
    # "login" endpoint's URL - combining the two keeps the destination
    # correct even if /login's actual path ever changes.
    return redirect(url_for("login"))


@app.route("/login")
def login():
    # abort(401) immediately stops this function and returns an HTTP
    # 401 Unauthorized response. Nothing after abort() ever executes.
    abort(401)
    this_is_never_executed()  # unreachable on purpose, mirrors the docs


NOT_FOUND_TEMPLATE = "<h1>404 - Page not found</h1><p>Sorry about that, not really but who cares!</p>"


# @app.errorhandler(404) registers a function to run whenever Flask
# would otherwise show its default error page for a 404.
@app.errorhandler(404)
def page_not_found(error):
    # Returning a (body, status_code) tuple tells Flask the response's
    # status should be 404, not the usual default of 200 OK.
    return render_template_string(NOT_FOUND_TEMPLATE), 404


# Run with:
#     $ flask --app advanced_01_redirects_and_errors run
#
#   GET /            -> 302 redirect to /login
#   GET /login       -> 401 Unauthorized
#   GET /nonexistent -> custom styled 404 page instead of Flask's default
