# =========================================================================
# TOPIC: Accessing Request Data
# GROUP: Language specifics
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#accessing-request-data
#
# Web apps need to react to whatever data the client sent. In Flask
# that information lives on the global "request" object. This file
# gives the broad overview; the more specific sub-topics (Context
# Locals, The Request Object, File Uploads, Cookies) each have their
# own file right after this one.
# =========================================================================

from flask import Flask, request

app = Flask(__name__)


@app.route("/whoami")
def whoami():
    # Even though "request" is imported as a plain module-level name,
    # it always reflects the CURRENT request being handled - this
    # works safely even with many simultaneous visitors, thanks to
    # "context locals" explained in langspec_04_context_locals.py.
    return (
        f"method={request.method} "
        f"path={request.path} "
        f"remote_addr={request.remote_addr}"
    )


# Run with:
#     $ flask --app langspec_03_accessing_request_data run
#
# Then visit http://127.0.0.1:5000/whoami and refresh - you'll see the
# request data change (method, path) as it reflects THIS request.
#
# Continue to:
#   langspec_04_context_locals.py     - how "request" can safely be global
#   langspec_05_the_request_object.py - request.method, .form, .args
#   langspec_06_file_uploads.py       - request.files
#   langspec_07_cookies.py            - request.cookies
