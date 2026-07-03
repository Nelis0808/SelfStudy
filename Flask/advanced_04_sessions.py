# =========================================================================
# TOPIC: Sessions
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#sessions
#
# The "session" object lets you store data specific to one visitor that
# persists from one request to the next - built on top of cookies, but
# cryptographically SIGNED with your app's secret key. The visitor can
# still see the cookie's contents, but cannot modify it undetected
# without knowing the secret key.
# =========================================================================

from flask import Flask, session, redirect, url_for, request

app = Flask(__name__)

# A secret key is REQUIRED to use sessions - it's what Flask uses to
# sign (not encrypt, just tamper-proof) the session cookie. Generate a
# real one with:
#     $ python -c 'import secrets; print(secrets.token_hex())'
# and load it from an environment variable or config file in real
# projects - never hard-code a production secret key in source control.
app.secret_key = b"_5#y2L\"F4Q8z\n\xec]/"


@app.route("/")
def index():
    # "username" in session checks whether that key currently exists
    # for THIS visitor's session cookie.
    if "username" in session:
        return f'Logged in as {session["username"]}'
    return "You are not logged in"


@app.route("/login", methods=["GET", "POST"])
def login():
    if request.method == "POST":
        # Assigning into session works like a dict - Flask handles
        # serializing it into the signed cookie automatically.
        session["username"] = request.form["username"]
        return redirect(url_for("index"))
    return """
        <form method="post">
            <p><input type=text name=username>
            <p><input type=submit value=Login>
        </form>
    """


@app.route("/logout")
def logout():
    # session.pop(key, default) removes a key if present, without
    # raising an error if it's already missing.
    session.pop("username", None)
    return redirect(url_for("index"))


# -------------------------------------------------------------------------
# CLIENT-SIDE VS SERVER-SIDE SESSIONS
# -------------------------------------------------------------------------
# By default Flask sessions are stored ENTIRELY in the signed cookie on
# the client, which has a size limit imposed by browsers. If you need
# larger or server-managed sessions, use one of the community
# extensions that implement server-side session storage.
#
# Run with:
#     $ flask --app advanced_04_sessions run
