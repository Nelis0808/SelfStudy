# =========================================================================
# TOPIC: Unique URLs / Redirection Behavior
# GROUP: Syntax
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#unique-urls-redirection-behavior
#
# Whether or not a route ends with a trailing slash changes how Flask
# treats requests that are missing (or adding) that slash.
# =========================================================================

from flask import Flask

app = Flask(__name__)


# This rule HAS a trailing slash. Think of it like a folder in a file
# system - Flask treats "/projects/" as the canonical URL. If a
# request comes in for "/projects" (no slash), Flask automatically
# redirects the browser to "/projects/" (adds the slash).
@app.route("/projects/")
def projects():
    return "The project page"


# This rule does NOT have a trailing slash. Think of it like the name
# of a file - "/about" is canonical. If a request comes in for
# "/about/" (WITH a slash), Flask returns a 404 Not Found instead of
# redirecting, because that's considered a different, nonexistent URL.
@app.route("/about")
def about():
    return "The about page"


# -------------------------------------------------------------------------
# WHY THIS MATTERS
# -------------------------------------------------------------------------
# Keeping URLs unique (only one canonical form per resource) helps
# search engines avoid indexing the same page twice under two
# different-looking addresses.
#
# Run with:
#     $ flask --app syntax_03_unique_urls_redirection run
#
#   GET /projects   -> 308 redirect -> GET /projects/ -> "The project page"
#   GET /projects/  -> "The project page"           (direct hit)
#   GET /about      -> "The about page"              (direct hit)
#   GET /about/     -> 404 Not Found
