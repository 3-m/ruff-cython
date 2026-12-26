# INT003: % operator in gettext function call
import gettext

# Python def baseline cases
gettext.gettext("Hello %s" % "world")  # INT003
gettext.ngettext("One %s" % "item", "Many %s" % "items", 1)  # INT003

# cdef function with % operator
cdef void check_cdef_printf(str name):
    gettext.gettext("Hello %s" % name)  # INT003
    gettext.ngettext("One %s" % name, "Many %s" % name, 1)  # INT003

# cpdef function with % operator
cpdef check_cpdef_printf(str name):
    gettext.gettext("Hello %s" % name)  # INT003
    gettext.ngettext("One %s" % name, "Many %s" % name, 1)  # INT003

# cdef class method with % operator
cdef class TestClass:
    def test_method(self, str name):
        gettext.gettext("Hello %s" % name)  # INT003
        gettext.ngettext("One %s" % name, "Many %s" % name, 1)  # INT003

# Baseline Python case: regular string (no violation)
gettext.gettext("Hello world")

# Negative case: % operator on variable instead of string
msg = "Hello %s" % "world"
gettext.gettext(msg)
