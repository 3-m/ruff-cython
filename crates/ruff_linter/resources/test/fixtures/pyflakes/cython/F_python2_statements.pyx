# `raise E, v` statements are kept as source text, but their loads still count as uses. The
# unrelated locals in these functions remain unused.
import os


def report(value):
    message = "value: %s" % value
    raise ValueError, (message, os.sep)
    unused = 1  # F841


def raise_value(error):
    value = 1
    unused = 1  # F841
    raise error, value


def execute(code, ns):
    unused = 1  # F841
    raise ValueError, (code, ns)


def print_literal():
    error = 1  # F841
    raise ValueError, "error value"


def expression_forms(error, stream, value, obj, values, index, traceback, call):
    tag = 1
    raise error, f"no such child: {tag}"
    raise error, obj.attribute
    raise error, values[index]
    raise error, value, traceback
    raise error, (call(value, index), [value, index], "value,index", f"{value},{index}")


def nested_opaque(value):
    def inner():
        raise ValueError, value

    return inner


class OpaqueClass:
    value = 1
    raise ValueError, value


def undefined_opaque():
    raise ValueError, missing_operand  # F821


def undefined():
    return missing  # F821
