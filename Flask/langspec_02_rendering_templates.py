# =========================================================================
# TOPIC: Rendering Templates
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#rendering-templates
#
# Building HTML by hand-concatenating Python strings is tedious and
# error-prone (you'd have to remember to escape every value yourself).
# Flask configures the Jinja template engine automatically so you can
# keep your HTML in separate ".html" files with placeholders that get
# filled in and auto-escaped for you.
#
# TO MAKE THIS WORK IN A REAL PROJECT:
#   Flask looks for a folder literally named "templates" next to your
#   application module (or inside your package). Because this bundle is
#   intentionally kept FLAT (no sub-folders), the companion template
#   used below ships as the flat file
#   "langspec_02_rendering_templates_hello.html" instead of
#   "templates/hello.html". See the ASCII diagram at the bottom for the
#   real folder layout you should use in your own project.
# =========================================================================

from flask import Flask, render_template

app = Flask(__name__)


# render_template() takes the template's filename as the first
# argument and any number of keyword arguments - those become
# variables available inside the template. Here "person" is passed
# through to hello.html and used with Jinja's {{ person }} syntax.
@app.route("/hello/")
@app.route("/hello/<name>")
def hello(name=None):
    return render_template("langspec_02_rendering_templates_hello.html", person=name)


# -------------------------------------------------------------------------
# REAL PROJECT LAYOUT
# -------------------------------------------------------------------------
# Case 1, a single module:
#     /application.py
#     /templates
#         hello.html
#
# Case 2, a package:
#     /application
#         __init__.py
#         /templates
#             hello.html
#
# Inside a template you automatically have access to config, request,
# session and g, plus the url_for() and get_flashed_messages()
# functions - no need to pass them in yourself.
#
# Automatic escaping means if "person" contained HTML, it would be
# shown as literal text, NOT executed - see langspec_01_html_escaping.py
# for why that matters. If you have HTML you deliberately trust, mark
# it safe with markupsafe.Markup or the |safe filter in the template.
#
# To actually run this example, copy the contents of
# langspec_02_rendering_templates_hello.html into a real
# "templates/hello.html" file next to this script, then run:
#
#     $ flask --app langspec_02_rendering_templates run
#
#   http://127.0.0.1:5000/hello/       -> "Hello, World!"
#   http://127.0.0.1:5000/hello/Alice  -> "Hello Alice!"
