pub const BUTTON_STYLES: &str = r#"
@layer base {
    .freyr-button {
        padding: 10px 20px;
        font-size: 16px;
        border: none;
        border-radius: 5px;
        cursor: pointer;
        transition: background-color 0.3s ease;
        display:inline-block; box-sizing:border-box; max-width:100%; overflow-wrap:anywhere;
    }

    a.freyr-button {
        text-decoration: none;
    }

    .btn-freyr {
        background-color: #3795BD;
        color: white;
    }

    .btn-primary {
        background-color: #007bff;
        color: white;
    }

    .btn-success {
        background-color: #28a745;
        color: white;
    }

    .btn-danger {
        background-color: #dc3545;
        color: white;
    }

    .btn-black {
        background-color: black;
        color: white;
    }

    .btn-transparent {
        background-color: transparent;
        color: black;
        border: 1px solid black;
    }

    .freyr-button:hover {
        filter: brightness(90%);
    }

    /* Media Queries for Responsive Design */
    @media (max-width: 600px) {
        .freyr-button {
            padding: 12px;
            font-size: 14px;
        }
    }

    @media (min-width: 601px) and (max-width: 768px) {
        .freyr-button {
            padding: 10px 15px;
            font-size: 15px;
        }
    }

    @media (min-width: 769px) {
        .freyr-button {
            width: auto;
            padding: 10px 20px;
            font-size: 16px;
        }
    }
}
"#;
