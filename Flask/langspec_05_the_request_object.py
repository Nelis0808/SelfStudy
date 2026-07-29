# =========================================================================
# TOPIC: The Request Object
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#the-request-object
#
# This is a closer look at the most commonly used pieces of the global
# "request" object: .method, .form (POST/PUT body data), and .args
# (query string data).
# =========================================================================

from flask import Flask, request, render_template_string

app = Flask(__name__)


def valid_login(username, password):
    # Stand-in for real authentication logic.
    return username == "admin" and password == "secret"


def log_the_user_in(username):
    return f"Welcome back, {username}!"


LOGIN_FORM = """
<form method="post">
  <p><input type=text name=username>
  <p><input type=password name=password>
  <p><input type=submit value=Login>
</form>
{% if error %}<p style="color:red">{{ error }}</p>{% endif %}
"""


@app.route("/login", methods=["POST", "GET"])
def login():
    error = None
    # request.method tells you which HTTP verb this particular request
    # used, so one function can behave differently for GET vs POST.
    if request.method == "POST":
        # request.form is a dict-like object holding data submitted by
        # an HTML <form> with method="post" (form-encoded body data).
        # Using request.form['key'] raises a KeyError (shown to the
        # visitor as an HTTP 400 Bad Request) if the key is missing -
        # useful because malformed submissions get a sensible response
        # automatically, without extra code from you.
        if valid_login(request.form["username"], request.form["password"]):
            return log_the_user_in(request.form["username"])
        else:
            error = "Invalid username/password"
    # Reached on GET, or after a failed POST above.
    return render_template_string(LOGIN_FORM, error=error)


@app.route("/search")
def search():
    # request.args holds data from the URL's query string
    # (?key=value&key2=value2), i.e. GET parameters. Prefer .get() with
    # a default over request.args['key'] so a missing/renamed
    # parameter shows a friendly result instead of a raw 400 error.
    searchword = request.args.get("key", "a")
    return f"You searched for: {searchword!r}"


# Run with:
#     $ flask --app langspec_05_the_request_object run
#
#   GET  /login              -> shows the login form
#   POST /login (u=admin,p=secret) -> "Welcome back, admin!"
#   GET  /search?key=flask   -> "You searched for: 'flask'"
#   GET  /search             -> "You searched for: ''"
