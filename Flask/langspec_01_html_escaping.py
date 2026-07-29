# =========================================================================
# TOPIC: HTML Escaping
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#html-escaping
#
# When your response is HTML (Flask's default response type), ANY
# user-supplied value that gets embedded in that HTML must be escaped
# so that special characters like < > & " are turned into harmless
# text instead of live markup or script. Otherwise a malicious visitor
# could inject their own HTML/JavaScript into your page.
# =========================================================================

from flask import Flask, request
from markupsafe import escape

app = Flask(__name__)


@app.route("/hello")
def hello():
    # request.args.get(...) reads a query-string parameter (see
    # langspec_05_the_request_object.py for more on "args"). The
    # user fully controls this value, so it must be escaped before
    # being placed inside an HTML string.
    name = request.args.get("name", "no name given...")

    # escape() converts dangerous characters into their safe HTML
    # entity equivalents. For example "<" becomes "&lt;" so the
    # browser displays it as text rather than treating it as a tag.
    return f"Hello, {escape(name)}!"


# -------------------------------------------------------------------------
# WHY THIS MATTERS
# -------------------------------------------------------------------------
# Try visiting (with the server running):
#
#   /hello?name=<script>alert("bad")</script>
#
# Without escape(), the browser would try to execute that <script> tag
# (a classic Cross-Site Scripting / XSS attack). WITH escape(), the
# tag is rendered as inert text on the page instead.
#
# Templates rendered through Jinja (see
# langspec_02_rendering_templates.py) apply this same escaping
# AUTOMATICALLY for any ".html", ".htm", ".xml" or ".xhtml" template,
# so you rarely need to call escape() by hand once you switch to
# render_template(). It's shown manually here because this route
# builds its HTML directly as a Python string.
#
# Run with:
#     $ flask --app langspec_01_html_escaping run
