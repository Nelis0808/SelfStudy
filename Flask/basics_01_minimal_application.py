# =========================================================================
# TOPIC: The Minimal Application
# GROUP: Basics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#a-minimal-application
#
# STYLE NOTE: this bundle follows the same "comment directly above the
# code it explains" style as the original HTML guide. Since this is a
# .py file, native Python "#" comments are used instead of HTML
# <!-- --> comments, but every concept still gets its own explanation.
#
# A Flask application is, at its core, just a Python object (an
# instance of the Flask class) that a WSGI server knows how to call for
# every incoming HTTP request. The lines below are the entire
# "hello world" of Flask.
# =========================================================================

# 1) Import the Flask class. An instance of this class will BE our
#    WSGI application - the object your web server actually talks to.
from flask import Flask

# 2) Create an instance of the Flask class.
#    The first argument is the name of the application's module or
#    package. __name__ is a convenient shortcut that works correctly
#    whether this file is run directly or imported, and it tells Flask
#    where to look on disk for resources like the "templates" and
#    "static" folders (see basics_03_static_files.py and
#    langspec_02_rendering_templates.py).
app = Flask(__name__)


# 3) Use the @app.route() decorator to bind a URL to a Python function.
#    Whenever a browser requests "/", Flask calls this function and
#    uses whatever it returns as the HTTP response body.
@app.route("/")
def hello_world():
    # 4) The default content type of a returned string is text/html,
    #    so any HTML you put in the string is rendered by the browser.
    return "<p>Hello, World!</p>"


# -------------------------------------------------------------------------
# HOW TO RUN THIS FILE
# -------------------------------------------------------------------------
# Do NOT name a real project file "flask.py" - that would shadow the
# actual "flask" package and break the import above.
#
# From a terminal, in the same folder as this file, run:
#
#     $ flask --app basics_01_minimal_application run
#
# You should see output similar to:
#
#     * Serving Flask app 'basics_01_minimal_application'
#     * Running on http://127.0.0.1:5000 (Press CTRL+C to quit)
#
# Then visit http://127.0.0.1:5000/ in your browser to see the greeting.
#
# SHORTCUT: if you name the file "app.py" or "wsgi.py" you can omit
# --app entirely and just run:
#
#     $ flask run
#
# EXTERNAL VISIBILITY: by default the dev server only answers requests
# from your own computer (127.0.0.1 = localhost). If you trust everyone
# on your network and want other devices to reach it, bind to all
# interfaces:
#
#     $ flask run --host=0.0.0.0
#
# If port 5000 is already taken you will see an "Address already in
# use" style OSError - either stop the other program or add
# "--port 5001" to the run command.
