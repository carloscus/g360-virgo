use g360_virgo::ffi::structs::{
    TimeoutOrVersion, HICON, HWND, ICONINFO, MSG, NOTIFYICONDATAW, POINT, RECT, WINDOWINFO,
    WNDCLASSW,
};

#[test]
fn notifyicondataw_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 956);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, cb_size), 0);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_wnd), 4);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_id), 8);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_flags), 12);
        assert_eq!(
            std::mem::offset_of!(NOTIFYICONDATAW, u_callback_message),
            16
        );
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_icon), 20);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_tip), 24);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state), 280);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state_mask), 284);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info), 288);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, union), 800);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info_title), 804);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_info_flags), 932);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, guid_item), 936);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_balloon_icon), 952);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<NOTIFYICONDATAW>(), 976);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, cb_size), 0);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_wnd), 8);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_id), 16);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, u_flags), 20);
        assert_eq!(
            std::mem::offset_of!(NOTIFYICONDATAW, u_callback_message),
            24
        );
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_icon), 32);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_tip), 40);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state), 296);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_state_mask), 300);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info), 304);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, union), 816);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, sz_info_title), 820);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, dw_info_flags), 948);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, guid_item), 952);
        assert_eq!(std::mem::offset_of!(NOTIFYICONDATAW, h_balloon_icon), 968);
    }
}

#[test]
fn iconinfo_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<ICONINFO>(), 20);
        assert_eq!(std::mem::offset_of!(ICONINFO, f_icon), 0);
        assert_eq!(std::mem::offset_of!(ICONINFO, x_hotspot), 4);
        assert_eq!(std::mem::offset_of!(ICONINFO, y_hotspot), 8);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_mask), 12);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_color), 16);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<ICONINFO>(), 32);
        assert_eq!(std::mem::offset_of!(ICONINFO, f_icon), 0);
        assert_eq!(std::mem::offset_of!(ICONINFO, x_hotspot), 4);
        assert_eq!(std::mem::offset_of!(ICONINFO, y_hotspot), 8);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_mask), 16);
        assert_eq!(std::mem::offset_of!(ICONINFO, hbm_color), 24);
    }
}

#[test]
fn windowinfo_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<WINDOWINFO>(), 60);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cb_size), 0);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_window), 4);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_client), 20);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_style), 36);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_ex_style), 40);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_window_status), 44);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cx_window_borders), 48);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cy_window_borders), 52);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, atom_window_type), 56);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, w_creator_version), 58);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<WINDOWINFO>(), 60);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cb_size), 0);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_window), 4);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, rc_client), 20);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_style), 36);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_ex_style), 40);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, dw_window_status), 44);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cx_window_borders), 48);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, cy_window_borders), 52);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, atom_window_type), 56);
        assert_eq!(std::mem::offset_of!(WINDOWINFO, w_creator_version), 58);
    }
}

#[test]
fn msg_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<MSG>(), 28);
        assert_eq!(std::mem::offset_of!(MSG, hwnd), 0);
        assert_eq!(std::mem::offset_of!(MSG, message), 4);
        assert_eq!(std::mem::offset_of!(MSG, w_param), 8);
        assert_eq!(std::mem::offset_of!(MSG, l_param), 12);
        assert_eq!(std::mem::offset_of!(MSG, time), 16);
        assert_eq!(std::mem::offset_of!(MSG, pt), 20);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<MSG>(), 48);
        assert_eq!(std::mem::offset_of!(MSG, hwnd), 0);
        assert_eq!(std::mem::offset_of!(MSG, message), 8);
        assert_eq!(std::mem::offset_of!(MSG, w_param), 16);
        assert_eq!(std::mem::offset_of!(MSG, l_param), 24);
        assert_eq!(std::mem::offset_of!(MSG, time), 32);
        assert_eq!(std::mem::offset_of!(MSG, pt), 36);
    }
}

#[test]
fn rect_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<RECT>(), 16);
        assert_eq!(std::mem::offset_of!(RECT, left), 0);
        assert_eq!(std::mem::offset_of!(RECT, top), 4);
        assert_eq!(std::mem::offset_of!(RECT, right), 8);
        assert_eq!(std::mem::offset_of!(RECT, bottom), 12);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<RECT>(), 16);
        assert_eq!(std::mem::offset_of!(RECT, left), 0);
        assert_eq!(std::mem::offset_of!(RECT, top), 4);
        assert_eq!(std::mem::offset_of!(RECT, right), 8);
        assert_eq!(std::mem::offset_of!(RECT, bottom), 12);
    }
}

#[test]
fn point_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<POINT>(), 8);
        assert_eq!(std::mem::offset_of!(POINT, x), 0);
        assert_eq!(std::mem::offset_of!(POINT, y), 4);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<POINT>(), 8);
        assert_eq!(std::mem::offset_of!(POINT, x), 0);
        assert_eq!(std::mem::offset_of!(POINT, y), 4);
    }
}

#[test]
fn wndclassw_layout() {
    #[cfg(target_pointer_width = "32")]
    {
        assert_eq!(std::mem::size_of::<WNDCLASSW>(), 40);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, style), 0);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpfn_wnd_proc), 4);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_cls_extra), 8);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_wnd_extra), 12);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_instance), 16);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_icon), 20);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_cursor), 24);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, hbr_background), 28);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_menu_name), 32);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_class_name), 36);
    }

    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<WNDCLASSW>(), 72);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, style), 0);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpfn_wnd_proc), 8);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_cls_extra), 16);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, cb_wnd_extra), 20);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_instance), 24);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_icon), 32);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, h_cursor), 40);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, hbr_background), 48);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_menu_name), 56);
        assert_eq!(std::mem::offset_of!(WNDCLASSW, lpsz_class_name), 64);
    }
}

#[test]
fn notifyicondataw_size_matches_the_cb_size_written_by_the_app() {
    let expected = std::mem::size_of::<NOTIFYICONDATAW>();
    let nid = NOTIFYICONDATAW {
        cb_size: expected as u32,
        h_wnd: 0,
        u_id: 0,
        u_flags: 0,
        u_callback_message: 0,
        h_icon: 0,
        sz_tip: [0; 128],
        dw_state: 0,
        dw_state_mask: 0,
        sz_info: [0; 256],
        union: TimeoutOrVersion { u_timeout: 0 },
        sz_info_title: [0; 64],
        dw_info_flags: 0,
        guid_item: [0; 16],
        h_balloon_icon: 0,
    };

    assert_eq!(nid.cb_size as usize, expected);
}

#[test]
fn timeout_or_version_union_layout() {
    assert_eq!(std::mem::size_of::<TimeoutOrVersion>(), 4);
    assert_eq!(std::mem::align_of::<TimeoutOrVersion>(), 4);
    assert_eq!(std::mem::offset_of!(TimeoutOrVersion, u_timeout), 0);
    assert_eq!(std::mem::offset_of!(TimeoutOrVersion, u_version), 0);
}

#[test]
fn win32_handle_sizes_match_pointer_size() {
    assert_eq!(std::mem::size_of::<HWND>(), std::mem::size_of::<isize>());
    assert_eq!(std::mem::size_of::<HICON>(), std::mem::size_of::<isize>());
}
