"""Tests for Screen, Ui widgets, RecordingNavigator, @store, and mount()."""

from __future__ import annotations

import pytest
from adon import Screen, action, state, store
from adon.testing import mount


def test_screen_mount_and_navigation() -> None:
    class LoginScreen(Screen):
        error = state("")

        @action
        def submit(self) -> None:
            if not self.ui.email.text:
                self.error = "Email required"
                return
            self.go("/orders", source="login")

    scr = mount(LoginScreen, ids=["email", "password"])
    scr.submit()
    assert scr.error == "Email required"

    scr.ui.email.text = "dev@adon.dev"
    scr.submit()
    assert scr._navigator.history == [("go", "/orders", {"source": "login"})]  # type: ignore[attr-defined]

    with pytest.raises(AttributeError, match="no widget with id 'missing'"):
        _ = scr.ui.missing


def test_store_persist_validation() -> None:
    @store(persist="secure")
    class AuthStore:
        token = state("")

    assert AuthStore.__adon_store__ == {"persist": "secure"}  # type: ignore[attr-defined]

    with pytest.raises(ValueError, match="persist"):

        @store(persist="cloud")
        class BadStore:
            pass
