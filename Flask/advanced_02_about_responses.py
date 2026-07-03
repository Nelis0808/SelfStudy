# =========================================================================
# TOPIC: About Responses
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#about-responses
#
# Whatever a view function returns gets converted into a real Response
# object automatically. Flask follows a specific set of rules to decide
# HOW to convert it - this file walks through each case.
# =========================================================================

from flask import Flask, make_response

app = Flask(__name__)


# CASE 1: returning a plain string -> 200 OK, text/html, body = string.
@app.route("/case-string")
def case_string():
    return "just a string becomes a 200 OK text/html response"


# CASE 2: returning a dict or list -> automatically converted to JSON
# via jsonify() under the hood (see advanced_03_apis_with_json.py).
@app.route("/case-dict")
def case_dict():
    return {"message": "dicts become JSON automatically"}


# CASE 3: returning a (body, status) tuple overrides the status code.
@app.route("/case-status")
def case_status():
    return "Created!", 201


# CASE 4: returning a (body, headers) tuple, or (body, status, headers),
# lets you add/override response headers directly.
@app.route("/case-headers")
def case_headers():
    return "custom header attached", 200, {"X-Powered-By": "Flask quickstart demo"}


# CASE 5: using make_response() explicitly when you need to build the
# response object first and then keep modifying it (e.g. to set a
# cookie - see langspec_07_cookies.py - or add several headers).
@app.route("/case-make-response")
def case_make_response():
    resp = make_response("built with make_response()")
    resp.headers["X-Example"] = "A value"
    return resp


# Run with:
#     $ flask --app advanced_02_about_responses run
# and visit each /case-* route to see how the response differs.
