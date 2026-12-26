# parse_options: {"mode": "cython"}
def f(a, b, c, obj):
    try:
        raise a()
    except ValueError, name:
        pass
    except (a, b), c[1]:
        pass
    except ValueError, obj.attr:
        pass
    except ValueError, (c[0], obj.attr):
        pass
    except ValueError, [first, *rest]:
        pass
