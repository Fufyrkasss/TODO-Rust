const nameInput = document.querySelector(".login");
const emailInput = document.querySelector(".email");
const passwordInput = document.querySelector(".password");
const button = document.querySelector(".auth");

button.addEventListener("click", async () => {
    const name = nameInput.value;
    const email = emailInput.value;
    const password = passwordInput.value;

    console.log(name);
    console.log(email);
    console.log(password);

    const response = await fetch("/register", {
        method: "POST",
        headers: {
            "Content-Type": "application/json"
        },
        body: JSON.stringify({
            name: name,
            email: email,
            password: password
        })
    });

    const data = await response.json();

    if (!response.ok) {
        alert(data.error || "Ошибка регистрации");
        return;
    }

    window.location.href = "/my_user";
});

const loginButton = document.querySelector(".login-button");

loginButton.addEventListener("click", () => {
    window.location.href = "/log_in";
});