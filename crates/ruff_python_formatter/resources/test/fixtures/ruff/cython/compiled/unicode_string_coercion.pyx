def example():
    cdef const char *value = u"\u0061"
    return <bytes>value


def example_escape_case():
    cdef const char *value = u"\u004A"
    return <bytes>value


def example_implicit_concatenation():
    cdef const char *value = u"\u0061" "b"
    return <bytes>value


def example_unprefixed_escape_case():
    cdef const char *value = "<xml>\U0001F92A</xml>"
    return <bytes>value
