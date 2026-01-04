import "./Header.css";

function Header() {
  return (
    <header className="header">
      <h1>Telem UI</h1>
      <div className="status-indicator">
        <div className="status-dot" />
        <span>Monitoring Active</span>
      </div>
    </header>
  );
}

export default Header;
