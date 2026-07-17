# =========================================================================
# TOPIC: Static Files
# GROUP: Basics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#static-files
#
# Dynamic web apps still need static assets - CSS, JavaScript, images.
# In production your web server (nginx, etc.) should serve these
# directly, but Flask's dev server can serve them for you too.
#
# TO MAKE THIS WORK IN A REAL PROJECT:
#   Flask automatically serves any file placed in a folder literally
#   named "static" that lives next to your application module/package.
#   Because this whole bundle is intentionally kept FLAT (no
#   sub-folders, per the exercise rules), the companion stylesheet for
#   this demo is shipped as the flat file
#   "basics_03_static_files_style.css" instead of "static/style.css".
#   In a real project you would create a "static" folder and put
#   style.css inside it - see the ASCII diagram below.
# =========================================================================

from flask import Flask, url_for

app = Flask(__name__)


@app.route("/")
def index():
    # Inside a real request/template you would generate the URL to a
    # static file with the special "static" endpoint name, like this:
    #
    #     url_for('static', filename='style.css')
    #
    # That call returns "/static/style.css" - Flask maps requests for
    # that path straight to the file on disk at static/style.css.
    #
    # We call it here inside a request context (a real route) so you
    # can see the generated URL in your browser.
    css_url = url_for("static", filename="style.css")
    return (
        "<!doctype html>"
        "<html>"
        "<head>"
        # Deze regel vertelt de browser dat hij je CSS-bestand moet inladen:
        f'<link rel="stylesheet" href="{css_url}">'
        "</head>"
        "<body>"
        "<h1>Static files demo</h1>"
        f"<p>url_for('static', filename='style.css') produced: {css_url}</p>"
        "<p>De browser laadt nu het echte bestand in uit de map: static/style.css</p>"
        "</body>"
        "</html>"
    )


# -------------------------------------------------------------------------
# REAL PROJECT LAYOUT (what you would actually create on disk)
# -------------------------------------------------------------------------
#     /your_project
#         app.py
#         /static
#             style.css      <-- served automatically at /static/style.css
#             /images
#                 logo.png   <-- served automatically at /static/images/logo.png
#
# and in an HTML template you would link it with:
#
#     <link rel="stylesheet" href="{{ url_for('static', filename='style.css') }}">
#
# Run this file with:
#
#     $ flask --app basics_03_static_files run
