from .helpers import error_of, interpret


def test_inner_variables_not_in_output():
    assert interpret("BEGIN y := 2; BEGIN a := 3; b := a + y END; x := 11 END.") == {
        "x": 11, "y": 2
    }


def test_inner_block_updates_outer_variable():
    assert interpret("BEGIN x := 1; BEGIN x := x + 1; y := 10 END; z := x END.") == {
        "x": 2, "z": 2
    }


def test_no_shadowing_deeply_nested():
    src = """
    BEGIN
      x := 1;
      BEGIN
        BEGIN
          BEGIN
            x := 42
          END
        END
      END
    END.
    """
    assert interpret(src) == {"x": 42}


def test_inner_read_sees_outer_variable():
    assert interpret("BEGIN x := 5; BEGIN BEGIN y := x END END; z := x END.") == {
        "x": 5, "z": 5
    }


def test_variable_created_in_inner_block_is_not_visible_after_it():
    category, line, col, message = error_of("BEGIN BEGIN a := 1 END; b := a END.")
    assert category == "runtime"
    assert message == "undefined variable 'a'"
    assert (line, col) == (1, 30)


def test_sibling_blocks_do_not_share_variables():
    category, *_, message = error_of(
        "BEGIN BEGIN a := 1 END; BEGIN b := a END END."
    )
    assert category == "runtime"
    assert message == "undefined variable 'a'"


def test_sibling_block_recreates_variable_independently():
    # 'a' создаётся заново в каждом блоке и в корень не попадает
    assert interpret("BEGIN BEGIN a := 1 END; BEGIN a := 2 END; x := 0 END.") == {"x": 0}


def test_variable_created_in_middle_block_is_visible_to_deeper_block_only():
    src = """
    BEGIN
      BEGIN
        m := 1;
        BEGIN
          m := m + 1;
          n := m
        END;
        k := m
      END;
      r := 0
    END.
    """
    assert interpret(src) == {"r": 0}


def test_update_goes_to_nearest_visible_variable():
    # затенения нет: во всех вложенных блоках обновляется корневая 'x'
    src = """
    BEGIN
      x := 1;
      BEGIN
        x := 2;
        BEGIN
          x := 3
        END
      END
    END.
    """
    assert interpret(src) == {"x": 3}


def test_new_variable_created_in_current_scope_not_in_outer():
    src = """
    BEGIN
      BEGIN
        y := 1;
        BEGIN
          y := y + 1
        END;
        z := y
      END;
      w := 7
    END.
    """
    assert interpret(src) == {"w": 7}


def test_only_root_scope_printed_for_empty_root():
    assert interpret("BEGIN BEGIN a := 1; b := 2 END END.") == {}