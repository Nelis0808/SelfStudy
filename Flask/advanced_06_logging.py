# =========================================================================
# TOPIC: Logging
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#logging
#
# Every Flask app has a preconfigured logger, ready to use as
# app.logger, so you don't need to set up Python's logging module
# yourself just to record what's happening.
# =========================================================================

from flask import Flask

app = Flask(__name__)


@app.route("/")
def index():
    # app.logger is a standard library logging.Logger instance. Use
    # the right severity level for the situation - .debug() for
    # verbose diagnostics, .info() for normal events, .warning() for
    # unexpected-but-recoverable situations, .error()/.critical() for
    # serious problems.
    app.logger.debug("A value for debugging")
    app.logger.warning("A warning occurred (%d apples)", 42)
    app.logger.error("An error occurred")
    return "Check your terminal - three log lines were just written."


# Run with:
#     $ flask --app advanced_06_logging run
# then visit / and look at the terminal running the server - you will
# see the warning and error lines (by default the built-in level
# filters out plain .debug() messages unless debug mode is enabled).
