# =========================================================================
# TOPIC: Context Locals
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#context-locals
#
# "request" (and a few other Flask objects like session and g) are
# global Python names, yet somehow each simultaneous visitor gets their
# OWN correct request data instead of everyone stepping on each other.
# This works because these globals are actually PROXIES to data that is
# local to the current context (typically the thread handling one
# request), not literal shared global state.
# =========================================================================

from flask import Flask, request

app = Flask(__name__)


@app.route("/hello", methods=["GET", "POST"])
def hello():
    return f"path={request.path} method={request.method}"
    
# -------------------------------------------------------------------------
# WHY THIS MATTERS FOR TESTING / SCRIPTS
# -------------------------------------------------------------------------
# Outside of an actual incoming HTTP request (e.g. in a unit test, or a
# plain script like this one), there IS no request to be a proxy for -
# using request.path here at module level would raise a RuntimeError.
#
# The fix is to create a fake request context yourself with
# test_request_context(), used as a "with" block. Everything inside
# that block behaves as though a real request came in.
# with app.test_request_context("/hello", method="POST"):
#     # Now we can safely inspect "request" even though nothing is
#     # actually running a web server right now.
#     assert request.path == "/hello"
#     assert request.method == "POST"
#     print("Inside test_request_context: it behaved like a real request!")

# There is also a lower-level option, request_context(), which accepts
# a full raw WSGI environment dict if you need to simulate something
# more specific than test_request_context()'s convenience arguments:
#
#     with app.request_context(environ):
#         assert request.method == "POST"
#
# Run this file directly to see the assertions pass:
#     $ python langspec_04_context_locals.py
#
# Or run it as a normal Flask app:
#     $ flask --app langspec_04_context_locals run
