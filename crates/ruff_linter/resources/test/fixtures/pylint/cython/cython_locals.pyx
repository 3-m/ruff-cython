import cython as cy
from cython import int as cint
from cython import locals as c_locals


@cy.locals(item=cy.int)
def module_alias(values):
    for index, item in enumerate(values):
        values[index]

    return [values[index] for index, item in enumerate(values)]


@c_locals(item=cint)
def imported_alias(values):
    for index, item in enumerate(values):
        values[index]


@cy.locals(item=list)
def builtin_object_local(values):
    for index, item in enumerate(values):
        values[index]  # PLR1736


@cy.locals(item=object)
def object_local(values):
    for index, item in enumerate(values):
        values[index]  # PLR1736


@cy.locals(item=cy.object)
def cython_object_local(values):
    for index, item in enumerate(values):
        values[index]  # PLR1736


def nested_scope(values):
    @cy.locals(item=cy.int)
    def typed(values):
        for index, item in enumerate(values):
            values[index]

    def untyped(values):
        for index, item in enumerate(values):
            values[index]  # PLR1736


cdef class Container:
    @cy.locals(item=cy.int)
    def method(self, values):
        for index, item in enumerate(values):
            values[index]
