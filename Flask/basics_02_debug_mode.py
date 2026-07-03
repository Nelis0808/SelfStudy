# =========================================================================
# TOPIC: Debug Mode
# GROUP: Basics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#debug-mode
#
# The "flask run" command can do more than just start the development
# server. Enabling debug mode gives you two things during development:
#   1. The server auto-reloads whenever your source code changes.
#   2. An interactive in-browser debugger appears if an unhandled
#      exception happens while handling a request.
# =========================================================================

from flask import Flask

app = Flask(__name__)


@app.route("/")
def index():
    return "Debug mode demo - try visiting /crash to see the debugger."


# This route intentionally raises an exception so you can see what the
# interactive debugger looks like when debug mode is turned on.
@app.route("/crash")
def crash():
    # ZeroDivisionError is unhandled on purpose - with debug mode ON,
    # Flask/Werkzeug will show a traceback with an interactive Python
    # console in the browser instead of a generic 500 error page.
    return str(1 / 0)


# -------------------------------------------------------------------------
# HOW TO RUN WITH DEBUG MODE ON
# -------------------------------------------------------------------------
# Add the --debug flag to the run command:
#
#     $ flask --app basics_02_debug_mode run --debug
#
# Expected startup output:
#
#     * Serving Flask app 'basics_02_debug_mode'
#     * Debug mode: on
#     * Running on http://127.0.0.1:5000 (Press CTRL+C to quit)
#     * Restarting with stat
#     * Debugger is active!
#     * Debugger PIN: nnn-nnn-nnn
#
# Now edit this file while the server is running (e.g. change the text
# in index()) and save - the dev server restarts itself automatically,
# no need to stop/start it by hand.
#
# Visit http://127.0.0.1:5000/crash to see the interactive debugger
# triggered by the ZeroDivisionError above.
# -------------------------------------------------------------------------
# SECURITY WARNING
# -------------------------------------------------------------------------
# The interactive debugger can execute ARBITRARY Python code from the
# browser. It is protected by a PIN, but it is still a major security
# risk. NEVER enable debug mode (and never run the Werkzeug development
# server at all) in a production environment. See the "Deploying to a
# Web Server" topic (advanced_09_deploying.py) for production options.
