# INT002: .format() in gettext function call
import gettext

# Python def baseline cases
gettext.gettext("Hello {}".format("world"))  # INT002
gettext.ngettext("One {}".format("item"), "Many {}".format("items"), 1)  # INT002

# cdef function with .format()
cdef void check_cdef_format(str name):
    gettext.gettext("Hello {}".format(name))  # INT002
    gettext.ngettext("One {}".format(name), "Many {}".format(name), 1)  # INT002

# cpdef function with .format()
cpdef check_cpdef_format(str name):
    gettext.gettext("Hello {}".format(name))  # INT002
    gettext.ngettext("One {}".format(name), "Many {}".format(name), 1)  # INT002

# cdef class method with .format()
cdef class TestClass:
    def test_method(self, str name):
        gettext.gettext("Hello {}".format(name))  # INT002
        gettext.ngettext("One {}".format(name), "Many {}".format(name), 1)  # INT002

# Baseline Python case: regular string (no violation)
gettext.gettext("Hello world")

# Negative case: format method on variable instead of string
msg = "Hello"
gettext.gettext(msg)
