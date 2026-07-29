# =========================================================================
# TOPIC: Message Flashing
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#message-flashing
#
# "Flashing" lets you record a short message at the end of ONE request
# and have it show up on the VERY NEXT request only - a common pattern
# for feedback like "Your changes were saved." after a redirect.
# =========================================================================

from flask import (
    Flask, flash, redirect, url_for,
    render_template_string, get_flashed_messages # not used/needed, only in PAGE_TEMPLATE
)

app = Flask(__name__)
# flash() stores its message in the session, so a secret key is
# required here too - see advanced_04_sessions.py for details.
app.secret_key = b"replace-with-a-real-random-secret-key"

PAGE_TEMPLATE = """
<!-- get_flashed_messages() is available inside templates automatically
     without importing anything - it returns and CONSUMES (removes)
     every pending flashed message. -->
{% for message in get_flashed_messages() %}
  <p style="color: green;">{{ message }}</p>
{% endfor %}
<p><a href="{{ url_for('do_action') }}">Trigger an action</a></p>
"""


@app.route("/")
def index():
    return render_template_string(PAGE_TEMPLATE)


@app.route("/do-action")
def do_action():
    # flash() queues a message to be shown on the NEXT request that
    # reads it (typically right after a redirect like this one).
    flash("Action completed successfully!")
    return redirect(url_for("index"))


# Run with:
#     $ flask --app advanced_05_message_flashing run
#
#   GET /            -> plain page, no message yet
#   GET /do-action    -> flashes a message, then redirects to /
#   (the redirected GET /) -> shows "Action completed successfully!"
#   refreshing / again      -> message is gone (it was only shown once)
