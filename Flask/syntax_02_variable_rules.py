# =========================================================================
# TOPIC: Variable Rules
# GROUP: Syntax
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#variable-rules
#
# You can add dynamic sections to a URL by wrapping a name in angle
# brackets: <variable_name>. Flask passes that piece of the URL to your
# view function as a keyword argument with the same name.
# =========================================================================

from markupsafe import escape
from flask import Flask

app = Flask(__name__)


# <username> matches any single path segment (no slashes) and is passed
# to show_user_profile() as the "username" keyword argument. We escape
# it with markupsafe.escape() before returning it in HTML, because it
# comes straight from the user and must not be trusted (see
# langspec_01_html_escaping.py for more detail on why).
@app.route("/user/<username>")
def show_user_profile(username):
    return f"Hello, user named {escape(username)}"


# You can restrict what a variable is allowed to match, and convert its
# type automatically, by prefixing it with a converter name:
# <converter:variable_name>. Here "int" means only positive integers
# are accepted, and post_id already arrives as a Python int, not a str.
@app.route("/post/<int:post_id>")
def show_post(post_id):
    return f"Post {post_id}"


# The "path" converter behaves like the default "string" converter but
# ALSO accepts slashes, so it can capture an entire remaining path.
@app.route("/path/<path:subpath>")
def show_subpath(subpath):
    return f"Subpath {escape(subpath)}"


# -------------------------------------------------------------------------
# BUILT-IN CONVERTER TYPES
# -------------------------------------------------------------------------
#   string  (default) any text without a slash
#   int     positive integers
#   float   positive floating point values
#   path    like string, but also accepts slashes
#   uuid    accepts UUID strings
#
# Try it out after running:
#     $ flask --app syntax_02_variable_rules run
#
#   http://127.0.0.1:5000/user/alice        -> "User alice"
#   http://127.0.0.1:5000/post/42           -> "Post 42"
#   http://127.0.0.1:5000/post/abc          -> 404 (not an int)
#   http://127.0.0.1:5000/path/a/b/c        -> "Subpath a/b/c"
