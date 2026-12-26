def uses_companion_item(values):
    global item
    result = []
    for index, item in enumerate(values):
        result.append(values[index])
    return result


def shadows_companion_item(values):
    for index, item in enumerate(values):
        values[index]  # PLR1736


def uses_companion_item_in_comprehension(values):
    global item
    return [values[index] for index, item in enumerate(values)]


def uses_companion_item_in_local_comprehension(values):
    return [values[index] for index, item in enumerate(values)]
