# =========================================================================
# TOPIC: Using Flask Extensions
# GROUP: Advanced
# REFERENCE: https://flask.palletsprojects.com/en/stable/quickstart/#using-flask-extensions
#
# Extensions are separately-installed Python packages that add features
# Flask itself doesn't ship with - database integration, form
# validation, authentication, and more. They follow a common pattern:
# install with pip, import, then initialize by passing your app object.
# =========================================================================

# This is a REFERENCE example - it shows the standard extension
# pattern using Flask-SQLAlchemy (a very common extension for talking
# to a database), without requiring it to actually be installed to
# read and understand this file.
#
# To really run this you would first install the extension:
#     $ pip install flask-sqlalchemy

from flask import Flask

app = Flask(__name__)

# Nearly every Flask extension follows this same two-step pattern:
#   1. import the extension's class
#   2. construct it, passing your Flask app in (either directly, or
#      via an init_app(app) call for larger projects)
#
#     from flask_sqlalchemy import SQLAlchemy
#
#     app.config["SQLALCHEMY_DATABASE_URI"] = "sqlite:///example.db"
#     db = SQLAlchemy(app)
#
#     class User(db.Model):
#         id = db.Column(db.Integer, primary_key=True)
#         username = db.Column(db.String(80), unique=True, nullable=False)
#
#     with app.app_context():
#         db.create_all()
#
#     @app.route("/users/<username>")
#     def show_user(username):
#         user = db.session.execute(
#             db.select(User).filter_by(username=username)
#         ).scalar_one_or_none()
#         return f"Found user id {user.id}" if user else "No such user", (200 if user else 404)


@app.route("/")
def index():
    return (
        "This file documents the Flask extension pattern using "
        "Flask-SQLAlchemy as the example (see the comments above). "
        "Install it with 'pip install flask-sqlalchemy' to actually "
        "run that portion."
    )


# -------------------------------------------------------------------------
# FINDING EXTENSIONS
# -------------------------------------------------------------------------
# Flask maintains a curated list of extensions at:
#     https://flask.palletsprojects.com/en/stable/extensions/
# Popular examples include Flask-SQLAlchemy (databases), Flask-WTF
# (forms), Flask-Login (user sessions/auth), and Flask-Migrate (schema
# migrations).
#
# Run with:
#     $ flask --app advanced_08_using_flask_extensions run
