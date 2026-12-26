# Test: RUF002 - ambiguous-unicode-character-docstring
"""A lovely docstring (with a `U+FF09` parenthesis）."""  # RUF002

# Cython docstring with ambiguous unicode
cdef str cdef_get_greeting():
    """Ηello, world!"""  # RUF002
    return "hello"

cpdef str cpdef_get_greeting():
    """Ηello from cpdef!"""  # RUF002
    return "hello"

cdef class GreetingProvider:
    def get_greeting(self):
        """Ηello from cdef class!"""  # RUF002
        return "hello"

# OK: proper unicode
def get_greeting_py():
    """Hello, world!"""
    return "hello"
