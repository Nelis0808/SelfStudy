# =========================================================================
# TOPIC: APIs with JSON
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#apis-with-json
#
# JSON is the most common response format for an API. Returning a dict
# or list directly from a view is a shortcut for calling jsonify() on
# it - Flask converts it to a proper JSON response for you.
# =========================================================================

from flask import Flask, url_for

app = Flask(__name__)


def get_current_user():
    class User:
        username = "ada"
        theme    = "dark"
        image    = "ada.png"
    return User()


def get_all_users():
    class User:
        def __init__(self, name):
            self.name = name
        def to_json(self):
            return {"name": self.name}
    return [User("ada"), User("grace")]


# A dict returned from a view becomes a single JSON object in the
# response body, with header Content-Type: application/json.
@app.route("/me")
def me_api():
    user = get_current_user()
    return {
        "username": user.username,
        "theme": user.theme,
        # url_for still works fine inside JSON responses - it just
        # returns a plain string that gets embedded as a JSON value.
        "image": url_for("static", filename=user.image),
    }


# A list returned from a view becomes a JSON array.
@app.route("/users")
def users_api():
    users = get_all_users()
    return [u.to_json() for u in users]


# -------------------------------------------------------------------------
# NOTE ON COMPLEX DATA
# -------------------------------------------------------------------------
# Everything inside the dict/list you return must be JSON-serializable
# (strings, numbers, booleans, None, and nested dicts/lists of those).
# For complex objects such as database models, convert them to plain
# dicts first (as to_json() does above), or use a dedicated
# serialization library for larger applications.
#
# Run with:
#     $ flask --app advanced_03_apis_with_json run
#
#   GET /me    -> {"username": "ada", "theme": "dark", "image": "/static/ada.png"}
#   GET /users -> [{"name": "ada"}, {"name": "grace"}]
