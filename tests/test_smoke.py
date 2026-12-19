import tor


def test_package_imports() -> None:
    assert tor.__version__ == "0.1.0"
