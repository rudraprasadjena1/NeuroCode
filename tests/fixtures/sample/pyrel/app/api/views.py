from ..services import user_service
from . import helpers
from .helpers import helper_fn


def view_users():
    user_service()
    helpers.greet_helper()
    helper_fn()
