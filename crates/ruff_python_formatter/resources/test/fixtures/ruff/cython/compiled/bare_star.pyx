# Cython accepts a bare `*` with no keyword-only parameter after it. The formatter keeps it, and
# a trailing comma after it is a magic trailing comma.
def trailing(a, *):
    return a


def before_kwargs(*, **kwargs):  # Trailing comment.
    return kwargs


cdef class Reader:
    def from_bytes(self, bytes data, *):
        return data


ignore_rest = lambda a, *: a


def magic_trailing_comma(a, *,):
    return a
