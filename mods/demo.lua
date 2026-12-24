function on_load()
    register_block("ruby")
    print("[mod demo] đã nạp")
end

function on_place(x, y, z, name)
    print("[mod demo] đặt " .. name .. " tại " .. x .. "," .. y .. "," .. z)
end

function on_break(x, y, z, name)
    print("[mod demo] phá " .. name .. " tại " .. x .. "," .. y .. "," .. z)
end

function on_tick(tick)
    if tick % 20 == 0 then
        print("[mod demo] tick " .. tick)
    end
end
